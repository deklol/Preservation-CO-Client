//! Reproducible native-server reference, intersected with the frozen client data.
use crate::Result;
use std::{collections::BTreeMap, ffi::OsString, fmt::Write, fs, path::Path};

fn read(path: &Path) -> Result<Vec<u8>> {
    if fs::metadata(path)?.len() > 16 * 1024 * 1024 {
        return Err("Catalog input exceeds 16 MiB".into());
    }
    Ok(fs::read(path)?)
}

fn magic_names(bytes: &[u8]) -> Result<BTreeMap<(u32, u32), String>> {
    fn word(b: &[u8], o: usize) -> u32 {
        u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
    }
    if bytes.len() < 4 {
        return Err("Truncated MagicType header".into());
    }
    let count = word(bytes, 0) as usize;
    if count > 4096 || bytes.len() != 4 + count * (4 + 1584) {
        return Err("Unsupported MagicType record layout".into());
    }
    let mut result = BTreeMap::new();
    for i in 0..count {
        let o = 4 + count * 4 + i * 1584;
        let kind = word(bytes, o);
        let level = word(bytes, o + 40);
        if kind.checked_mul(10).and_then(|v| v.checked_add(level)) != Some(word(bytes, 4 + i * 4)) {
            return Err("MagicType index/record mismatch".into());
        }
        let name = &bytes[o + 8..o + 24];
        let name = name.split(|&b| b == 0).next().unwrap();
        let (name, _, errors) = encoding_rs::WINDOWS_1252.decode(name);
        if errors {
            return Err("Invalid client magic name encoding".into());
        }
        if name.contains(['\n', '\r']) {
            return Err("Invalid magic name".into());
        }
        // The original table includes repeated type/level records for summons.
        // Keep the first English label; those records are not separate skills.
        result
            .entry((kind, level))
            .or_insert_with(|| name.replace('|', "\\|").replace('`', "&#96;"));
    }
    Ok(result)
}

fn rows(path: &Path, fields: usize) -> Result<Vec<Vec<String>>> {
    let bytes = read(path)?;
    let text = std::str::from_utf8(&bytes)?;
    text.lines()
        .map(|line| {
            let row: Vec<_> = line.split('\t').map(str::to_owned).collect();
            if row.len() != fields {
                return Err("Unexpected catalog TSV column count".into());
            }
            Ok(row)
        })
        .collect()
}

pub fn run(args: &[OsString]) -> Result<()> {
    if args.len() != 3 {
        return Err("admin-catalog <repo> <export-directory> <new-markdown>".into());
    }
    let repo = Path::new(&args[0]);
    let source = Path::new(&args[1]);
    let output = Path::new(&args[2]);
    if output.exists() {
        return Err("Catalog output already exists".into());
    }
    let sql_output = output.with_extension("sql");
    if sql_output.exists() {
        return Err("Catalog SQL output already exists".into());
    }
    let ini = repo.join("assets/5065/ini");
    for path in [
        ini.join("WeaponSkillLevelExp.ini"),
        source.join("WeaponSkillLevelExp.ini"),
    ] {
        let bytes = read(&path)?;
        let levels = std::str::from_utf8(&bytes)?
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                let (level, exp) = line
                    .split_once(',')
                    .ok_or("Invalid proficiency experience row")?;
                let _: u64 = exp.trim().parse()?;
                Ok(level.trim().parse::<u32>()?)
            })
            .collect::<Result<Vec<_>>>()?;
        if !levels.into_iter().eq(1..=20) {
            return Err("Unexpected proficiency level range; review catalog cap".into());
        }
    }
    let names = magic_names(&read(&ini.join("MagicType.dat"))?)?;
    let mut item_bytes = read(&ini.join("itemtype.dat"))?;
    sandbox_data::dat::decrypt(&mut item_bytes, 0);
    let (item_text, _, errors) = encoding_rs::WINDOWS_1252.decode(&item_bytes);
    if errors {
        return Err("Invalid client item text encoding".into());
    }
    if !item_text.starts_with("Amount=") {
        return Err("Invalid decrypted itemtype header".into());
    }
    let mut item_names = BTreeMap::new();
    for line in item_text.lines().skip(1) {
        let mut fields = line.split_whitespace();
        if let (Some(id), Some(name)) = (fields.next(), fields.next()) {
            let id = id.parse::<u32>()?;
            let label = if name.is_ascii() {
                name.replace('~', " ").replace('|', "\\|")
            } else {
                format!("Untranslated client item {id}")
            };
            item_names.insert(id, label);
        }
    }
    let mut doc = String::from(
        "# Native skill and equipment catalog\n\nSee [the command reference](server-admin.md) for all GM/PM commands and argument syntax.\n\nGenerated from the prepared native database and the original 5065 client. These are data limits, not a claim that every command or skill has been exercised live. No items or skills are granted by generating this file.\n\n## Weapon proficiencies\n\nThe command is `/awardwskill <weapon type> <level>` (two l characters in `wskill`), not `/awardwskil`. Both supplied proficiency experience tables end at level 20. Legacy aliases are included because they occur in the client table; this does not prove an equipable weapon exists for each alias.\n\n| Type | Client name | Maximum level | Command |\n| --- | --- | --- | --- |\n",
    );
    for (gem, token) in [(700003, "phoenix"), (700013, "dragon")] {
        if !item_names
            .get(&gem)
            .is_some_and(|name| name.to_ascii_lowercase().contains(token))
        {
            return Err("Client gem type/name mismatch".into());
        }
    }
    let skill_bytes = read(&ini.join("WeaponSkillName.ini"))?;
    for line in std::str::from_utf8(&skill_bytes)?.lines() {
        if let Some((id, name)) = line.split_once(',') {
            let id: u32 = id.trim().parse()?;
            writeln!(
                doc,
                "| {id} | {} | 20 | `/awardwskill {id} 20` |",
                name.trim()
            )?;
        }
    }
    let mut magic: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for row in rows(&source.join("magic.tsv"), 9)? {
        magic
            .entry(row[0].parse()?)
            .or_default()
            .push(row[1].parse()?);
    }
    writeln!(
        doc,
        "\n## Magic skills\n\nAll {} server types are listed, including NPC, monster and internal skills. Maximum means the stored server level, usually starting at 0. The command creates level 0 then advances; gaps or missing client records are flagged. Profession, weapon, rebirth, XP-state and target restrictions still apply. A listed spell is not necessarily usable by your current class.\n\n| Type | Original English client name | Server levels | Maximum | Command | Client coverage |\n| --- | --- | --- | --- | --- | --- |",
        magic.len()
    )?;
    for (kind, mut levels) in magic {
        levels.sort_unstable();
        levels.dedup();
        let max = *levels.last().ok_or("Empty magic group")?;
        let name = levels
            .iter()
            .find_map(|level| names.get(&(kind, *level)))
            .map(String::as_str)
            .unwrap_or("No client entry (server/internal)");
        let complete = levels
            .iter()
            .all(|level| names.contains_key(&(kind, *level)));
        let contiguous = levels.iter().copied().eq(0..=max);
        let range = if contiguous {
            format!("0–{max}")
        } else {
            levels
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        };
        let coverage = if complete {
            "All server levels present"
        } else {
            "Missing client levels; do not assume usable"
        };
        writeln!(
            doc,
            "| {kind} | {name} | {range} | {max} | `/awardmagic {kind} {max}` | {coverage}{} |",
            if contiguous {
                ""
            } else {
                "; non-contiguous server levels"
            }
        )?;
    }
    doc.push_str("\n## Highest-level Super equipment by family\n\n`/awarditem <item type ID>` accepts **one argument only**. Base commands grant Super quality with default attributes. The two action columns instead create **Super +12, two filled sockets, -7% damage blessing and +255 HP enchantment**, using native item creation. Physical = two Super Dragon Gems (13/13); caster = two Super Phoenix Gems (3/3). These actions must first be installed using the guarded helper in [the command reference](server-admin.md#upgraded-equipment), then reloaded. No extended `/awarditem` syntax exists.\n\nEvery entry exists in both the native database and original client. Selection is the highest required level in each equipment family, quality digit 9 (Super); equal-level ties prefer the higher type ID. Requirements use native profession codes. This does not bypass equip requirements or determine the best gems for every build.\n\n| Family | Client name | Level | Profession | Super base command | Fully upgraded physical | Fully upgraded caster | +12 data |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n");
    let additions = rows(&source.join("item-additions.tsv"), 10)?;
    let plus12: std::collections::BTreeSet<u32> = additions
        .iter()
        .filter(|r| r[1].parse::<u32>().ok() == Some(12))
        .map(|r| r[0].parse())
        .collect::<std::result::Result<_, _>>()?;
    let mut best: BTreeMap<u32, (u32, u32, u32)> = BTreeMap::new();
    for row in rows(&source.join("items.tsv"), 19)? {
        let id: u32 = row[0].parse()?;
        let level: u32 = row[4].parse()?;
        let prof: u32 = row[2].parse()?;
        if id % 10 != 9 || !item_names.contains_key(&id) || !(100_000..1_000_000).contains(&id) {
            continue;
        }
        let family = id / 1000;
        if !(110..200).contains(&family) && !(410..600).contains(&family) && family != 900 {
            continue;
        }
        let entry = best.entry(family).or_insert((level, id, prof));
        if (level, id) > (entry.0, entry.1) {
            *entry = (level, id, prof);
        }
    }
    let mut sql = String::from(
        "-- Generated native 5065 lab grant actions. Apply only with the guarded guest helper.\n",
    );
    let action_rows = rows(&source.join("actions.tsv"), 6)?;
    for (&family, &(level, id, prof)) in &best {
        let physical = 1_900_000_000 + family * 2;
        let caster = physical + 1;
        for (action, gem) in [(physical, 13), (caster, 3)] {
            if action_rows
                .iter()
                .any(|r| r[..3].iter().any(|s| s.parse::<u32>().ok() == Some(action)))
            {
                return Err("Grant action ID conflicts with existing action or link".into());
            }
            writeln!(
                sql,
                "INSERT IGNORE INTO cq.cq_action (id,id_next,id_nextfail,type,data,param) VALUES ({action},0,0,501,{id},'0 0 0 {gem} {gem} 0 0 12 7 255 0 3');"
            )?;
        }
        // Publish the addition lookup candidates explicitly; weapon families use
        // native grouped addition keys, so do not infer absence from one exact ID.
        let exact = id / 10 * 10;
        let grouped = if (410..500).contains(&family) && family != 421 {
            444_000 + id % 1000 - id % 10
        } else if (510..600).contains(&family) {
            555_000 + id % 1000 - id % 10
        } else {
            exact
        };
        let plus = if plus12.contains(&exact) {
            format!("{exact}")
        } else if plus12.contains(&grouped) {
            format!("{grouped} (shared weapon candidate)")
        } else {
            String::from("No candidate found; bonus stats unverified")
        };
        writeln!(
            doc,
            "| {family} | {} | {level} | {prof} | `/awarditem {id}` | `/action {physical}` | `/action {caster}` | {plus} |",
            item_names[&id]
        )?;
    }
    doc.push_str("\n## Class loadouts\n\nEach command grants one item into inventory. Keep enough free slots. Run a weapon command twice for a matching Trojan pair, or choose another one-handed weapon from the family table. Water and Fire share equipment here. These are maximum-level offensive examples, not defensive/PvP optimizations.\n\n| Class | Slot | Item / level | Super base command | Fully upgraded command |\n| --- | --- | --- | --- | --- |\n");
    for (class, magic, families) in [
        (
            "Trojan",
            false,
            &[
                (118, "Head"),
                (130, "Armor"),
                (410, "Right weapon"),
                (480, "Left weapon"),
                (120, "Necklace"),
                (150, "Ring"),
                (160, "Boots"),
            ][..],
        ),
        (
            "Warrior",
            false,
            &[
                (111, "Helmet"),
                (131, "Armor"),
                (410, "One-handed weapon"),
                (900, "Shield"),
                (120, "Necklace"),
                (150, "Ring"),
                (160, "Boots"),
            ][..],
        ),
        (
            "Archer",
            false,
            &[
                (113, "Hat"),
                (133, "Armor"),
                (500, "Bow"),
                (120, "Necklace"),
                (150, "Ring"),
                (160, "Boots"),
            ][..],
        ),
        (
            "Water Taoist",
            true,
            &[
                (114, "Cap"),
                (134, "Robe"),
                (421, "Backsword"),
                (121, "Bag"),
                (152, "Bracelet"),
                (160, "Boots"),
            ][..],
        ),
        (
            "Fire Taoist",
            true,
            &[
                (114, "Cap"),
                (134, "Robe"),
                (421, "Backsword"),
                (121, "Bag"),
                (152, "Bracelet"),
                (160, "Boots"),
            ][..],
        ),
    ] {
        for &(family, slot) in families {
            let &(level, id, _) = best.get(&family).ok_or("Missing class equipment family")?;
            let action = 1_900_000_000 + family * 2 + u32::from(magic);
            writeln!(
                doc,
                "| {class} | {slot} | {} / {level} | `/awarditem {id}` | `/action {action}` |",
                item_names[&id]
            )?;
        }
    }
    doc.push_str("\nWarrior can substitute a two-handed family such as 561 (wand), leaving the shield off. Archers also need arrows; arrows are consumables and are not assigned +12/sockets. Optional earrings, alternate headgear, heavy rings and other weapon families are listed above. Profession 15 = promoted Trojan, 25 = promoted Warrior, 45 = promoted Archer, 190 = native Taoist-family equipment mask; 0 has no profession requirement. Your current level-7 character cannot equip the level-120–130 set without progression changes; none were made by this work.\n");
    fs::write(sql_output, sql)?;
    fs::write(output, doc)?;
    println!("Wrote {}", output.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn binary_magic_rejects_wrong_length_and_index() {
        assert!(magic_names(&[]).is_err());
        assert!(magic_names(&4097u32.to_le_bytes()).is_err());
        let mut b = vec![0; 4 + 4 + 1584];
        b[..4].copy_from_slice(&1u32.to_le_bytes());
        b[4..8].copy_from_slice(&10001u32.to_le_bytes());
        b[8..12].copy_from_slice(&1000u32.to_le_bytes());
        b[16..23].copy_from_slice(b"Thunder");
        assert!(magic_names(&b).is_err());
        b[48..52].copy_from_slice(&1u32.to_le_bytes());
        assert_eq!(magic_names(&b).unwrap()[&(1000, 1)], "Thunder");
        b.pop();
        assert!(magic_names(&b).is_err());
    }
}
