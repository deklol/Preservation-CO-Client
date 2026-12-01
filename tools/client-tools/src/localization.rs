//! Private server localization: strict GBK decoding, protected parameters and guarded SQL.
use crate::Result;
use encoding_rs::GBK;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    fs,
    path::Path,
};

#[derive(Serialize, Deserialize, Debug)]
struct Row {
    table: String,
    id: u32,
    hex: String,
    text: String,
    fields: Vec<i64>,
}
#[derive(Serialize, Deserialize)]
struct Resource {
    name: String,
    sha256: String,
    text: String,
}
#[derive(Serialize, Deserialize)]
struct Plan {
    schema: u32,
    rows: Vec<Row>,
    resources: Vec<Resource>,
}
#[derive(Serialize, Deserialize)]
struct Change {
    table: String,
    id: u32,
    before: String,
    after: String,
}

fn is_cjk(c: char) -> bool {
    matches!(c, '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}')
}
fn unhex(s: &str) -> Result<Vec<u8>> {
    if !s.len().is_multiple_of(2) || s.len() > 65536 {
        return Err("Invalid hex text length".into());
    }
    s.as_bytes()
        .chunks_exact(2)
        .map(|v| Ok(u8::from_str_radix(std::str::from_utf8(v)?, 16)?))
        .collect()
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}
fn decode(bytes: &[u8]) -> Result<String> {
    GBK.decode_without_bom_handling_and_without_replacement(bytes)
        .map(|s| s.into_owned())
        .ok_or_else(|| "Invalid GBK input; refusing lossy conversion".into())
}
fn read_rows(source: &Path) -> Result<Vec<Row>> {
    let mut rows = Vec::new();
    for (file, table) in [
        ("npcs.tsv", "cq_npc"),
        ("monsters.tsv", "cq_monstertype"),
        ("dynamic-npcs.tsv", "cq_dynanpc"),
        ("actions.tsv", "cq_action"),
    ] {
        let mut seen = BTreeSet::new();
        for line in fs::read_to_string(source.join(file))?.lines() {
            let parts: Vec<_> = line.split('\t').collect();
            let action = table == "cq_action";
            if parts.len()
                != if action {
                    6
                } else if table == "cq_npc" {
                    4
                } else {
                    3
                }
            {
                return Err(format!("Unexpected {file} export columns").into());
            }
            let id = parts[0].parse()?;
            if !seen.insert(id) {
                return Err("Duplicate exported ID".into());
            }
            let raw = parts[if action { 5 } else { 1 }].to_owned();
            let fields = if action { &parts[1..5] } else { &parts[2..] };
            rows.push(Row {
                table: table.into(),
                id,
                text: decode(&unhex(&raw)?)?,
                hex: raw,
                fields: fields
                    .iter()
                    .map(|v| v.parse())
                    .collect::<std::result::Result<_, _>>()?,
            });
        }
    }
    Ok(rows)
}

/// Leave percent substitutions, printf conversions, numbers and escapes out of MT.
fn pieces(text: &str) -> Vec<(String, bool)> {
    let chars: Vec<char> = text.chars().collect();
    let mut output = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
        let begin = i;
        if chars[i] == '%' {
            i += 1;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || "_.$+-#".contains(chars[i]))
            {
                i += 1;
            }
            if i < chars.len() && chars[i] == '%' {
                i += 1;
            }
        } else if chars[i].is_ascii_digit() {
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_digit() || ".,:/-".contains(chars[i])) {
                i += 1;
            }
        } else if chars[i] == '\\' && i + 1 < chars.len() {
            i += 2;
        } else {
            i += 1;
            continue;
        }
        if start < begin {
            output.push((chars[start..begin].iter().collect(), false));
        }
        output.push((chars[begin..i].iter().collect(), true));
        start = i;
    }
    if start < chars.len() {
        output.push((chars[start..].iter().collect(), false));
    }
    output
}
fn visible_action(kind: i64) -> bool {
    matches!(
        kind,
        101 | 102 | 103 | 120 | 125 | 303 | 315 | 498 | 1010 | 1022 | 1101
    )
}
fn format_codes(text: &str) -> Vec<String> {
    let c: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut result = Vec::new();
    while i < c.len() {
        if c[i] != '%' {
            i += 1;
            continue;
        }
        let start = i;
        i += 1;
        if i < c.len() && c[i] == '%' {
            i += 1;
            result.push("%%".into());
            continue;
        }
        let mut end = i;
        while end < c.len() && (c[end].is_ascii_alphanumeric() || c[end] == '_') {
            end += 1;
        }
        if c[i..end].contains(&'_') {
            i = end;
        } else {
            while i < c.len() && "-+ #0".contains(c[i]) {
                i += 1;
            }
            while i < c.len() && c[i].is_ascii_digit() {
                i += 1;
            }
            if i + 1 < c.len() && c[i] == '.' && c[i + 1].is_ascii_digit() {
                i += 1;
                while i < c.len() && c[i].is_ascii_digit() {
                    i += 1;
                }
            }
            if i + 2 < c.len() && c[i..i + 3] == ['I', '6', '4'] {
                i += 3;
            }
            while i < c.len() && "hlLw".contains(c[i]) {
                i += 1;
            }
            if i < c.len() && "cCdiouxXeEfgGaAnpsSZ".contains(c[i]) {
                i += 1;
            } else {
                i = start + 1;
            }
        }
        result.push(c[start..i].iter().collect());
    }
    result
}
fn body(row: &Row) -> Result<(String, String, String)> {
    let kind = row.fields[2];
    if matches!(kind, 102 | 120 | 498) {
        let (text, link) = row
            .text
            .rsplit_once(' ')
            .ok_or("Missing dialog choice link")?;
        link.parse::<u32>()?;
        Ok((String::new(), text.into(), format!(" {link}")))
    } else if kind == 103 {
        let p: Vec<_> = row.text.splitn(3, ' ').collect();
        if p.len() != 3 {
            return Err("Invalid dialog input parameters".into());
        }
        p[0].parse::<u32>()?;
        p[1].parse::<u32>()?;
        Ok((format!("{} {} ", p[0], p[1]), p[2].into(), String::new()))
    } else {
        Ok((String::new(), row.text.clone(), String::new()))
    }
}
fn add_jobs(text: &str, jobs: &mut BTreeSet<String>) {
    for (part, protected) in pieces(&text.replace('~', " ")) {
        if !protected && part.chars().any(is_cjk) {
            jobs.insert(part.trim().into());
        }
    }
}
pub fn inspect(args: &[OsString]) -> Result<()> {
    if args.len() != 2 {
        return Err("usage: inspect-server-text <repo> <hex-export>".into());
    }
    let rows = read_rows(Path::new(&args[1]))?;
    for table in ["cq_npc", "cq_monstertype", "cq_dynanpc", "cq_action"] {
        let selected: Vec<_> = rows
            .iter()
            .filter(|r| r.table == table && r.text.chars().any(is_cjk))
            .collect();
        println!(
            "{table}: {} Chinese rows, {} distinct texts",
            selected.len(),
            selected
                .iter()
                .map(|r| &r.text)
                .collect::<BTreeSet<_>>()
                .len()
        );
    }
    Ok(())
}
pub fn prepare(args: &[OsString]) -> Result<()> {
    if args.len() != 3 {
        return Err("usage: prepare-server-english <repo> <hex-export> <new-output>".into());
    }
    let root = Path::new(&args[0]);
    if !root.join("AGENTS.md").is_file() {
        return Err("Expected the project repository".into());
    }
    let output = Path::new(&args[2]);
    if output.exists() {
        return Err("English plan output must be new".into());
    }
    let rows = read_rows(Path::new(&args[1]))?;
    let mut jobs = BTreeSet::new();
    for row in &rows {
        if row.table == "cq_action" {
            if visible_action(row.fields[2]) && row.text.chars().any(is_cjk) {
                add_jobs(&body(row)?.1, &mut jobs);
            }
        } else {
            add_jobs(&row.text, &mut jobs);
        }
    }
    let mut resources = Vec::new();
    for name in ["Cn_Res.ini", "StrRes.ini"] {
        let bytes = fs::read(Path::new(&args[1]).join(name))?;
        let text = decode(&bytes)?;
        for line in text.lines() {
            if let Some((_, value)) = line.split_once('=') {
                add_jobs(value, &mut jobs);
            }
        }
        resources.push(Resource {
            name: name.into(),
            sha256: format!("{:x}", Sha256::digest(&bytes)),
            text,
        });
    }
    fs::create_dir_all(output)?;
    fs::write(
        output.join("plan.json"),
        serde_json::to_vec_pretty(&Plan {
            schema: 1,
            rows,
            resources,
        })?,
    )?;
    fs::write(output.join("jobs.json"), serde_json::to_vec_pretty(&jobs)?)?;
    println!(
        "Prepared {} distinct translation segments; protected codes never enter the translation engine.",
        jobs.len()
    );
    Ok(())
}
fn ascii(text: &str) -> Result<String> {
    let text = text
        .replace('％', " percent")
        .chars()
        .map(|c| {
            if ('\u{ff01}'..='\u{ff5e}').contains(&c) {
                char::from_u32(c as u32 - 0xfee0).unwrap()
            } else {
                c
            }
        })
        .collect::<String>();
    let text = text
        .replace(['“', '”'], "\"")
        .replace(['‘', '’'], "'")
        .replace(['—', '–'], "-")
        .replace('…', "...")
        .replace('，', ",")
        .replace('。', ".")
        .replace('！', "!")
        .replace('？', "?")
        .replace('：', ":")
        .replace('；', ";")
        .replace('（', "(")
        .replace('）', ")")
        .replace('、', ",")
        .replace(['▁', '　'], " ")
        .replace('é', "e")
        .replace('ü', "u")
        .replace(['•', '♪'], "*")
        .replace('《', "<")
        .replace('》', ">")
        .replace('【', "[")
        .replace('】', "]")
        .replace('\u{a0}', " ");
    if !text.is_ascii() || text.bytes().any(|c| c < 32 && c != b'\t') {
        return Err(format!("Translation is not printable English: {text}").into());
    }
    Ok(text)
}
fn translate(text: &str, translations: &BTreeMap<String, String>) -> Result<String> {
    let mut output = String::new();
    for (part, protected) in pieces(&text.replace('~', " ")) {
        if protected || !part.chars().any(is_cjk) {
            output.push_str(&ascii(&part)?);
            continue;
        }
        let translated = translations
            .get(part.trim())
            .ok_or_else(|| format!("Missing translation: {}", part.trim()))?;
        let translated = ascii(translated)?;
        if translated.trim().is_empty() {
            return Err("Empty translation".into());
        }
        if !output.is_empty() && !output.ends_with(char::is_whitespace) {
            output.push(' ');
        }
        output.push_str(translated.trim());
        output.push(' ');
    }
    Ok(output.trim().to_owned())
}
fn short_name(text: &str) -> String {
    let words: Vec<String> = text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|s| {
            let mut c = s.chars();
            format!("{}{}", c.next().unwrap().to_ascii_uppercase(), c.as_str())
        })
        .collect();
    let mut name = words.concat();
    if name.is_empty() {
        name = "Unnamed".into();
    }
    if name.len() > 15 {
        name = words
            .iter()
            .filter(|s| !matches!(s.to_ascii_lowercase().as_str(), "the" | "of" | "a" | "an"))
            .cloned()
            .collect::<String>();
    }
    if name.len() > 15 {
        name = name
            .chars()
            .enumerate()
            .filter(|(i, c)| *i == 0 || !"aeiou".contains(*c))
            .map(|(_, c)| c)
            .collect();
    }
    name.truncate(15);
    name
}
fn chunks(text: &str, limit: usize) -> Result<Vec<String>> {
    if !text.is_ascii() {
        return Err("Non-ASCII text before length validation".into());
    }
    let mut result = Vec::new();
    let mut remaining = text.trim();
    while remaining.len() > limit {
        let cut = remaining[..=limit]
            .rfind(' ')
            .filter(|v| *v > 0)
            .ok_or("Cannot split an overlong protected token")?;
        result.push(remaining[..cut].into());
        remaining = remaining[cut..].trim_start();
    }
    result.push(remaining.into());
    Ok(result)
}
pub fn build(args: &[OsString]) -> Result<()> {
    build_mode(args, false)
}
pub fn events(args: &[OsString]) -> Result<()> {
    build_mode(args, true)
}
fn build_mode(args: &[OsString], events_only: bool) -> Result<()> {
    if args.len() != if events_only { 4 } else { 3 } {
        return Err(
            "usage: build-server-english <repo> <plan> <new-patch>; events requires <repo> <plan> <applied-patch> <new-patch>".into(),
        );
    }
    let root = Path::new(&args[0]);
    let directory = Path::new(&args[1]);
    let output = Path::new(&args[if events_only { 3 } else { 2 }]);
    let applied: BTreeSet<u32> = if events_only {
        let changes: Vec<Change> =
            serde_json::from_slice(&fs::read(Path::new(&args[2]).join("changes.json"))?)?;
        changes
            .into_iter()
            .filter(|c| c.table == "cq_action")
            .map(|c| c.id)
            .collect()
    } else {
        BTreeSet::new()
    };
    if output.exists() {
        return Err("English patch output must be new".into());
    }
    let plan: Plan = serde_json::from_slice(&fs::read(directory.join("plan.json"))?)?;
    if plan.schema != 1 {
        return Err("Unsupported translation plan".into());
    }
    for row in &plan.rows {
        if !matches!(
            row.table.as_str(),
            "cq_action" | "cq_npc" | "cq_dynanpc" | "cq_monstertype"
        ) || row.fields.len()
            != if row.table == "cq_action" {
                4
            } else if row.table == "cq_npc" {
                2
            } else {
                1
            }
            || decode(&unhex(&row.hex)?)? != row.text
        {
            return Err("Invalid or modified translation plan row".into());
        }
        if row.table == "cq_action"
            && row.fields[..3]
                .iter()
                .any(|v| *v < 0 || *v > i32::MAX as i64)
        {
            return Err("Native action field exceeds signed range".into());
        }
    }
    if plan.resources.len() != 2
        || plan.resources.iter().any(|r| {
            !matches!(r.name.as_str(), "Cn_Res.ini" | "StrRes.ini")
                || r.sha256.len() != 64
                || unhex(&r.sha256).is_err()
        })
    {
        return Err("Invalid resource plan".into());
    }
    let mut translations: BTreeMap<String, String> =
        serde_json::from_slice(&fs::read(directory.join("translations.json"))?)?;
    let overrides = root.join("tools/localization/english-overrides.json");
    if overrides.exists() {
        translations.extend(serde_json::from_slice::<BTreeMap<String, String>>(
            &fs::read(overrides)?,
        )?);
    }
    let reviewed_file = root.join("tools/localization/monster-names.json");
    let reviewed: Vec<crate::monster_review::Match> = if reviewed_file.exists() {
        serde_json::from_slice(&fs::read(reviewed_file)?)?
    } else {
        Vec::new()
    };
    let mut monster_names = BTreeMap::new();
    let mut source_names: BTreeMap<String, std::collections::BTreeSet<String>> = BTreeMap::new();
    for entry in &reviewed {
        let name = entry
            .name
            .as_ref()
            .ok_or("Unresolved reviewed monster name")?;
        if !name.is_ascii()
            || name.is_empty()
            || name.len() > 15
            || name.contains(char::is_whitespace)
            || entry.overlapping_regions == 0
        {
            return Err("Invalid reviewed monster identity".into());
        }
        if let Some(row) = plan
            .rows
            .iter()
            .find(|r| r.table == "cq_monstertype" && r.id == entry.id)
        {
            if row.text != entry.original_name || row.fields[0] as u32 != entry.lookface {
                return Err(format!(
                    "Reviewed monster {} does not match the original input",
                    entry.id
                )
                .into());
            }
            if monster_names.insert(entry.id, name.clone()).is_some() {
                return Err("Duplicate reviewed monster ID".into());
            }
            source_names
                .entry(entry.original_name.clone())
                .or_default()
                .insert(name.clone());
        }
    }
    let client_resource_bytes = fs::read(root.join("assets/5065/ini/StrRes.ini"))?;
    let client_resources = decode(&client_resource_bytes)?
        .lines()
        .filter_map(|line| {
            line.split_once('=')
                .filter(|(_, value)| value.is_ascii())
                .map(|(key, value)| (key.to_owned(), value.to_owned()))
        })
        .collect::<BTreeMap<_, _>>();
    let resource_overrides =
        fs::read_to_string(root.join("tools/localization/system-english.ini"))?
            .lines()
            .filter_map(|line| {
                line.split_once('=')
                    .map(|(key, value)| (key.to_owned(), value.to_owned()))
            })
            .collect::<BTreeMap<_, _>>();
    let mut names = BTreeMap::new();
    let mut used = BTreeMap::new();
    for row in plan
        .rows
        .iter()
        .filter(|r| r.table != "cq_action" && !r.text.chars().any(is_cjk))
    {
        used.insert(row.text.clone(), row.text.clone());
    }
    for (source, labels) in &source_names {
        if labels.len() == 1 {
            let name = labels.first().unwrap();
            names.insert(source.clone(), name.clone());
            used.insert(name.clone(), source.clone());
        } else if plan.rows.iter().any(|r| {
            r.table == "cq_action"
                && matches!(r.fields[2], 402 | 403 | 2006 | 2007 | 2008 | 2009)
                && r.text.split(' ').any(|token| token == source)
        }) {
            return Err(
                format!("Ambiguous reviewed monster has a name-bound action: {source}").into(),
            );
        }
    }
    for row in plan
        .rows
        .iter()
        .filter(|r| r.table != "cq_action" && r.text.chars().any(is_cjk))
    {
        if names.contains_key(&row.text) {
            continue;
        }
        let translated = translate(&row.text, &translations)?;
        // A model/TypeID can be shared by unrelated monsters; it is not identity.
        let mut name = short_name(&translated);
        if used.get(&name).is_some_and(|old| old != &row.text) {
            let base = name.clone();
            let mut suffix = 2;
            loop {
                let ending = suffix.to_string();
                name = format!("{}{}", &base[..base.len().min(15 - ending.len())], ending);
                if !used.contains_key(&name) {
                    break;
                }
                suffix += 1;
            }
        }
        used.insert(name.clone(), row.text.clone());
        names.insert(row.text.clone(), name);
    }
    let entity_file = root.join("tools/localization/entity-english.json");
    let entities: BTreeMap<String, String> = if entity_file.exists() {
        serde_json::from_slice(&fs::read(entity_file)?)?
    } else {
        BTreeMap::new()
    };
    for (source, english) in &entities {
        if !source.chars().any(is_cjk)
            || !english.is_ascii()
            || english.is_empty()
            || english.len() > 15
            || english.contains(char::is_whitespace)
        {
            return Err("Invalid reviewed entity name".into());
        }
        names
            .entry(source.clone())
            .or_insert_with(|| english.clone());
    }
    let mut sql = String::from("USE cq;\n");
    let mut checks = String::from("USE cq;\n");
    let mut after_checks = String::from("USE cq;\n");
    let mut changes = Vec::new();
    let mut inserted = Vec::new();
    let mut next_id = plan
        .rows
        .iter()
        .filter(|r| r.table == "cq_action")
        .map(|r| r.id)
        .max()
        .unwrap_or(0)
        .checked_add(1000)
        .ok_or("Action ID overflow")?;
    let mut skipped = Vec::new();
    for row in &plan.rows {
        let action = row.table == "cq_action";
        if events_only && applied.contains(&row.id) {
            continue;
        }
        if events_only
            && (!action
                || !matches!(row.fields[2], 402 | 403 | 2006 | 2007 | 2008 | 2009)
                || !row
                    .text
                    .split(' ')
                    .any(|token| entities.contains_key(token)))
        {
            continue;
        }
        let (new, chained) = if action {
            let kind = row.fields[2];
            if !row.text.chars().any(is_cjk) {
                continue;
            }
            if visible_action(kind) {
                let (prefix, text, suffix) = body(row)?;
                let english = translate(&text, &translations)?;
                let value = if matches!(kind, 102 | 103 | 120 | 498) {
                    english.replace(' ', "~")
                } else {
                    english
                };
                let value = format!("{prefix}{value}{suffix}");
                if value.len() > 127 {
                    if !matches!(kind, 101 | 125 | 303 | 1010 | 1022 | 1101) {
                        return Err(
                            format!("Review overlong option/label {}: {value}", row.id).into()
                        );
                    }
                    let split = chunks(&value, 127)
                        .map_err(|error| format!("Action {}: {error}: {value}", row.id))?;
                    (split[0].clone(), split[1..].to_vec())
                } else {
                    (value, Vec::new())
                }
            } else {
                let new = row
                    .text
                    .split(' ')
                    .map(|token| names.get(token).map(String::as_str).unwrap_or(token))
                    .collect::<Vec<_>>()
                    .join(" ");
                if new == row.text || !matches!(kind, 402 | 403 | 2006 | 2007 | 2008 | 2009) {
                    skipped.push((row.id, kind, row.text.clone()));
                    continue;
                }
                (new, Vec::new())
            }
        } else {
            let Some(name) = (if row.table == "cq_monstertype" {
                monster_names.get(&row.id)
            } else {
                None
            })
            .or_else(|| names.get(&row.text)) else {
                continue;
            };
            (name.clone(), Vec::new())
        };
        if !new.is_ascii() || new.len() > if action { 127 } else { 15 } {
            return Err(format!("Unsafe localized field {}:{}", row.table, row.id).into());
        }
        let column = if action { "param" } else { "name" };
        let extra = if action {
            format!(
                " AND id_next={} AND id_nextfail={} AND type={} AND data={}",
                row.fields[0], row.fields[1], row.fields[2], row.fields[3]
            )
        } else {
            format!(" AND lookface={}", row.fields[0])
        };
        let condition = format!("id={} AND HEX({column})='{}'{extra}", row.id, row.hex);
        checks.push_str(&format!(
            "SELECT COUNT(*) FROM {} WHERE {condition};\n",
            row.table
        ));
        let link = if chained.is_empty() {
            String::new()
        } else {
            format!(",id_next={next_id}")
        };
        sql.push_str(&format!(
            "UPDATE {} SET {column}=0x{}{link} WHERE {condition};\n",
            row.table,
            hex(new.as_bytes())
        ));
        after_checks.push_str(&format!(
            "SELECT COUNT(*) FROM {} WHERE id={} AND HEX({column})='{}'{};\n",
            row.table,
            row.id,
            hex(new.as_bytes()),
            if chained.is_empty() {
                String::new()
            } else {
                format!(" AND id_next={next_id}")
            }
        ));
        for (index, part) in chained.iter().enumerate() {
            if next_id >= i32::MAX as u32 {
                return Err("Action ID exceeds native signed range".into());
            }
            checks.push_str(&format!(
                "SELECT IF(COUNT(*)=0,1,0) FROM cq_action WHERE id={next_id};\n"
            ));
            let next = if index + 1 == chained.len() {
                row.fields[0] as u32
            } else {
                next_id + 1
            };
            sql.push_str(&format!("INSERT INTO cq_action (id,id_next,id_nextfail,type,data,param) VALUES ({next_id},{next},{},{},{},0x{});\n",row.fields[1],row.fields[2],row.fields[3],hex(part.as_bytes())));
            after_checks.push_str(&format!("SELECT COUNT(*) FROM cq_action WHERE id={next_id} AND id_next={next} AND HEX(param)='{}';\n",hex(part.as_bytes())));
            inserted.push(next_id);
            next_id += 1;
        }
        changes.push(Change {
            table: row.table.clone(),
            id: row.id,
            before: row.text.clone(),
            after: new,
        });
    }
    // Validate every output before creating the patch directory.
    let mut resource_outputs = Vec::new();
    let mut resources = Vec::new();
    for resource in plan.resources.iter().filter(|_| !events_only) {
        let mut lines = Vec::new();
        for line in resource.text.lines() {
            if let Some((key, value)) = line.split_once('=') {
                // These values are native sentinels, compared against stored data, not prose.
                let internal = matches!(
                    key,
                    "NOMATE_NAME" | "TITILE_NONE" | "SYNNAME_NONE" | "ACTIONSTR_NONE"
                );
                let client_english = client_resources
                    .get(key)
                    .filter(|english| format_codes(value) == format_codes(english));
                let english = if internal {
                    value.into()
                } else if resource.name == "Cn_Res.ini" && resource_overrides.contains_key(key) {
                    resource_overrides[key].clone()
                } else if let Some(english) =
                    client_english.filter(|_| resource.name == "StrRes.ini")
                {
                    english.clone()
                } else if value.chars().any(is_cjk) {
                    translate(value, &translations)?
                } else {
                    value.into()
                };
                if format_codes(value) != format_codes(&english) {
                    return Err(format!(
                        "Formatting codes changed in {}:{key}: {:?} -> {:?}",
                        resource.name,
                        format_codes(value),
                        format_codes(&english)
                    )
                    .into());
                }
                lines.push(format!("{key}={}", english));
            } else {
                lines.push(line.into());
            }
        }
        let text = lines.join("\r\n") + "\r\n";
        let (bytes, _, errors) = GBK.encode(&text);
        if errors {
            return Err("Unencodable English resource".into());
        }
        resources.push(serde_json::json!({"name":resource.name,"beforeSha256":resource.sha256,"afterSha256":format!("{:x}",Sha256::digest(&bytes))}));
        resource_outputs.push((resource.name.clone(), bytes.into_owned()));
    }
    fs::create_dir_all(output)?;
    for (name, text) in resource_outputs {
        fs::write(output.join(name), text)?;
    }
    fs::write(output.join("patch.sql"), sql.as_bytes())?;
    fs::write(output.join("preconditions.sql"), checks.as_bytes())?;
    fs::write(output.join("postconditions.sql"), after_checks.as_bytes())?;
    fs::write(
        output.join("changes.json"),
        serde_json::to_vec_pretty(&changes)?,
    )?;
    fs::write(
        output.join("names.json"),
        serde_json::to_vec_pretty(&names)?,
    )?;
    fs::write(
        output.join("untranslated-logic.json"),
        serde_json::to_vec_pretty(&skipped)?,
    )?;
    let manifest = serde_json::json!({"schema":1,"rows":changes.len(),"insertedActionIds":inserted,"checks":checks.lines().count()-1,"resources":resources,"patchSha256":format!("{:x}",Sha256::digest(sql.as_bytes())),"preconditionsSha256":format!("{:x}",Sha256::digest(checks.as_bytes())),"postconditionsSha256":format!("{:x}",Sha256::digest(after_checks.as_bytes()))});
    fs::write(
        output.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    println!(
        "English patch: {} guarded changes, {} continuation actions; {} non-display logic rows retained for review.",
        changes.len(),
        inserted.len(),
        skipped.len()
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict_gbk() {
        assert_eq!(
            decode(&unhex("D4D3BBF5B5EAC0CFB0E5").unwrap()).unwrap(),
            "杂货店老板"
        );
        assert!(decode(&[0x81]).is_err());
        assert!(unhex("A").is_err());
    }
    #[test]
    fn protects_codes() {
        let input = "你好%user_name，获得%d件，坐标86,78，\\t奖励";
        let spans = pieces(input);
        assert_eq!(
            spans.iter().map(|p| p.0.as_str()).collect::<String>(),
            input
        );
        assert_eq!(
            spans
                .iter()
                .filter(|p| p.1)
                .map(|p| p.0.as_str())
                .collect::<Vec<_>>(),
            ["%user_name", "%d", "86,78", "\\t"]
        );
    }
    #[test]
    fn format_validation_distinguishes_punctuation_and_variables() {
        assert_eq!(
            format_codes("%s defeated %s. %I64d %04u %d.%d %user_name %%"),
            ["%s", "%s", "%I64d", "%04u", "%d", "%d", "%user_name", "%%"]
        );
        assert_eq!(format_codes("50%% durability"), ["%%"]);
        assert_ne!(format_codes("%s %d"), format_codes("%d %s"));
        assert_ne!(format_codes("plain"), format_codes("plain %s"));
    }
    #[test]
    fn links_and_input() {
        let row = Row {
            table: "cq_action".into(),
            id: 1,
            hex: String::new(),
            text: "知道了。 1510".into(),
            fields: vec![0, 0, 102, 0],
        };
        assert_eq!(body(&row).unwrap().2, " 1510");
        let invalid = Row {
            text: "知道了。 execute".into(),
            ..row
        };
        assert!(body(&invalid).is_err());
    }
    #[test]
    fn split_without_losing_words() {
        let text = "A long sentence with %user_name and words.";
        assert_eq!(chunks(text, 18).unwrap().join(" "), text);
        assert!(chunks("%averylongprotectedtoken", 5).is_err());
    }
    #[test]
    fn missing_translation_is_fatal() {
        assert!(translate("中文", &BTreeMap::new()).is_err());
        assert!(ascii("未翻译").is_err());
        assert!(short_name("The Warehouse Supervisor").len() <= 15);
    }
    #[test]
    fn patch_preserves_quest_flow_and_rejects_modified_plan() {
        let root = std::env::temp_dir().join(format!(
            "english-fixture-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(root.join("assets/5065/ini")).unwrap();
        fs::create_dir_all(root.join("tools/localization")).unwrap();
        fs::create_dir_all(root.join("plan")).unwrap();
        let mut monster = b"[WrongSharedModelName]\r\nTypeID=104,105\r\n".to_vec();
        sandbox_data::dat::encrypt(&mut monster, 0);
        fs::write(root.join("assets/5065/ini/Monster.dat"), monster).unwrap();
        fs::write(root.join("assets/5065/ini/StrRes.ini"), "1=English\r\n").unwrap();
        fs::write(
            root.join("tools/localization/system-english.ini"),
            "STR_TEST=Hello %s\n",
        )
        .unwrap();
        let make_row = |id, text: &str, fields| Row {
            table: "cq_action".into(),
            id,
            hex: hex(&GBK.encode(text).0),
            text: text.into(),
            fields,
        };
        let mut plan = Plan {
            schema: 1,
            rows: vec![
                make_row(10, "中文", vec![20, 30, 101, 123]),
                make_row(20, "知道了。 0", vec![0, 0, 102, 0]),
            ],
            resources: vec![
                Resource {
                    name: "Cn_Res.ini".into(),
                    sha256: "0".repeat(64),
                    text: "STR_TEST=你好%s\r\n".into(),
                },
                Resource {
                    name: "StrRes.ini".into(),
                    sha256: "0".repeat(64),
                    text: "1=English\r\n".into(),
                },
            ],
        };
        plan.rows.push(Row {
            table: "cq_monstertype".into(),
            id: 99,
            hex: hex(&GBK.encode("雉鸡").0),
            text: "雉鸡".into(),
            fields: vec![105],
        });
        fs::write(root.join("tools/localization/monster-names.json"),serde_json::to_vec(&serde_json::json!([{
            "id":99,"original_name":"雉鸡","name":"Pheasant","score":150,"evidence":"Same map and region",
            "reference_ids":[1],"maps":[1002],"exact_regions":1,"overlapping_regions":1,"lookface":105,"level":1,"life":33
        }])).unwrap()).unwrap();
        fs::write(
            root.join("plan/plan.json"),
            serde_json::to_vec(&plan).unwrap(),
        )
        .unwrap();
        fs::write(
            root.join("plan/translations.json"),
            serde_json::to_vec(&BTreeMap::from([
                ("中文", "A complete sentence. ".repeat(12)),
                ("知道了。", "Understood.".into()),
            ]))
            .unwrap(),
        )
        .unwrap();
        let args = |name: &str| {
            vec![
                root.clone().into_os_string(),
                root.join("plan").into_os_string(),
                root.join(name).into_os_string(),
            ]
        };
        build(&args("patch")).unwrap();
        let sql = fs::read_to_string(root.join("patch/patch.sql")).unwrap();
        assert!(sql.contains("WHERE id=10 AND HEX(param)='D6D0CEC4' AND id_next=20 AND id_nextfail=30 AND type=101 AND data=123"));
        assert!(sql.contains("id_next=1020"));
        assert!(sql.contains("VALUES (1020,20,30,101,123,0x"));
        assert!(sql.contains(&format!("param=0x{} WHERE id=20", hex(b"Understood. 0"))));
        assert!(sql.contains(&format!("name=0x{} WHERE id=99", hex(b"Pheasant"))));
        assert!(!sql.contains("WrongSharedModelName"));
        // A supplement must not retry rows already translated by a prior patch.
        fs::write(
            root.join("tools/localization/entity-english.json"),
            "{\"雕像\":\"Statue\"}",
        )
        .unwrap();
        plan.rows.push(make_row(30, "雕像 1 2", vec![0, 0, 403, 0]));
        plan.rows.push(make_row(31, "雕像 1 2", vec![0, 0, 403, 0]));
        fs::write(
            root.join("plan/plan.json"),
            serde_json::to_vec(&plan).unwrap(),
        )
        .unwrap();
        fs::create_dir(root.join("applied")).unwrap();
        fs::write(
            root.join("applied/changes.json"),
            serde_json::to_vec(&vec![Change {
                table: "cq_action".into(),
                id: 30,
                before: "雕像 1 2".into(),
                after: "Statue 1 2".into(),
            }])
            .unwrap(),
        )
        .unwrap();
        events(&[
            root.clone().into_os_string(),
            root.join("plan").into_os_string(),
            root.join("applied").into_os_string(),
            root.join("events").into_os_string(),
        ])
        .unwrap();
        let supplement = fs::read_to_string(root.join("events/patch.sql")).unwrap();
        assert!(supplement.contains("WHERE id=31 "));
        assert!(!supplement.contains("WHERE id=30 "));
        assert!(!root.join("events/Cn_Res.ini").exists());
        plan.rows[0].table = "cq_user; DROP TABLE account".into();
        fs::write(
            root.join("plan/plan.json"),
            serde_json::to_vec(&plan).unwrap(),
        )
        .unwrap();
        assert!(build(&args("invalid")).is_err());
        assert!(!root.join("invalid").exists());
        fs::remove_dir_all(root).unwrap();
    }
}
