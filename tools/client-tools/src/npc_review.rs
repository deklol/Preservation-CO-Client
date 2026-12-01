//! Conservative Market placement review. Preserve native NPC identities/behavior.
use crate::Result;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, ffi::OsString, fs, path::Path};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Value {
    Null,
    Bytes(Vec<u8>),
}
type Row = BTreeMap<String, Value>;
fn text(v: &Value) -> String {
    match v {
        Value::Null => "NULL".into(),
        Value::Bytes(b) => String::from_utf8_lossy(b).into_owned(),
    }
}
fn n(row: &Row, key: &str) -> Result<u32> {
    let value = text(row.get(key).ok_or("Missing NPC field")?);
    value
        .parse()
        .map_err(|_| format!("Invalid NPC numeric field {key}: {value}").into())
}
fn read(path: &Path) -> Result<Vec<u8>> {
    if fs::metadata(path)?.len() > 64 * 1024 * 1024 {
        return Err("Oversized NPC reference".into());
    }
    Ok(fs::read(path)?)
}
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn space(b: &[u8], i: &mut usize) {
    while *i < b.len() && b[*i].is_ascii_whitespace() {
        *i += 1;
    }
}
fn atom(b: &[u8], i: &mut usize) -> Result<Value> {
    space(b, i);
    let mut value = Vec::new();
    if b.get(*i) == Some(&b'\'') {
        *i += 1;
        let mut closed = false;
        while *i < b.len() {
            let c = b[*i];
            *i += 1;
            if c == b'\'' {
                if b.get(*i) == Some(&b'\'') {
                    value.push(c);
                    *i += 1;
                } else {
                    closed = true;
                    break;
                }
            } else if c == b'\\' {
                let c = *b.get(*i).ok_or("Truncated SQL escape")?;
                *i += 1;
                value.push(match c {
                    b'0' => 0,
                    b'n' => b'\n',
                    b'r' => b'\r',
                    b't' => b'\t',
                    b'b' => 8,
                    b'Z' => 26,
                    _ => c,
                });
            } else {
                value.push(c);
            }
        }
        if !closed {
            return Err("Unterminated SQL value".into());
        }
        return Ok(Value::Bytes(value));
    }
    let start = *i;
    while *i < b.len() && ![b',', b')'].contains(&b[*i]) {
        *i += 1;
    }
    let token = b[start..*i].trim_ascii();
    if token.is_empty() {
        return Err("Empty SQL value".into());
    }
    if token.eq_ignore_ascii_case(b"NULL") {
        return Ok(Value::Null);
    }
    if token.starts_with(b"0x") {
        let s = std::str::from_utf8(&token[2..])?;
        if s.len() % 2 != 0 {
            return Err("Odd SQL hex literal".into());
        }
        for i in (0..s.len()).step_by(2) {
            value.push(u8::from_str_radix(&s[i..i + 2], 16)?);
        }
        return Ok(Value::Bytes(value));
    }
    if !token
        .iter()
        .all(|c| c.is_ascii_digit() || [b'-', b'+', b'.'].contains(c))
    {
        return Err("Unsupported SQL expression in catalog".into());
    }
    let canonical = std::str::from_utf8(token)?.parse::<i128>()?.to_string();
    Ok(Value::Bytes(canonical.into_bytes()))
}
fn tuples(b: &[u8]) -> Result<Vec<Vec<Value>>> {
    let mut i = 0;
    let mut rows = Vec::new();
    loop {
        space(b, &mut i);
        if b.get(i) != Some(&b'(') {
            return Err("Expected SQL tuple".into());
        }
        i += 1;
        let mut row = Vec::new();
        loop {
            row.push(atom(b, &mut i)?);
            space(b, &mut i);
            match b.get(i) {
                Some(b',') => i += 1,
                Some(b')') => {
                    i += 1;
                    break;
                }
                _ => return Err("Invalid SQL tuple separator".into()),
            }
        }
        rows.push(row);
        if rows.len() > 100000 {
            return Err("Oversized SQL catalog".into());
        }
        space(b, &mut i);
        match b.get(i) {
            Some(b',') => i += 1,
            Some(b';') => {
                i += 1;
                space(b, &mut i);
                if i != b.len() {
                    return Err("Trailing SQL catalog text".into());
                }
                break;
            }
            None => break,
            _ => return Err("Invalid SQL tuple suffix".into()),
        }
    }
    Ok(rows)
}
fn unquote(s: &str) -> String {
    s.trim().trim_matches(['`', '"']).to_ascii_lowercase()
}
fn catalog(bytes: &[u8], table: &str) -> Result<Vec<Row>> {
    let mut schema = Vec::new();
    let mut in_schema = false;
    let mut result = Vec::new();
    for line in bytes.split(|b| *b == b'\n') {
        let line = line.trim_ascii();
        let header = String::from_utf8_lossy(line);
        if header.starts_with(&format!("CREATE TABLE `{table}`"))
            || header.starts_with(&format!("CREATE TABLE IF NOT EXISTS `{table}`"))
        {
            in_schema = true;
            continue;
        }
        if in_schema {
            if line.starts_with(b")") {
                in_schema = false;
            } else if line.starts_with(b"`") {
                schema.push(
                    header
                        .split('`')
                        .nth(1)
                        .ok_or("Invalid schema column")?
                        .to_ascii_lowercase(),
                );
            }
            continue;
        }
        let prefixes = [
            format!("INSERT INTO `{table}` "),
            format!("INSERT INTO \"{table}\" "),
            format!("INSERT INTO {table} "),
        ];
        if !prefixes.iter().any(|p| line.starts_with(p.as_bytes())) {
            continue;
        }
        let at = line
            .windows(6)
            .position(|w| w == b"VALUES")
            .ok_or("Missing SQL VALUES")?;
        let before = std::str::from_utf8(&line[..at])?;
        let columns = if let Some(start) = before.find('(') {
            let end = before.rfind(')').ok_or("Missing SQL column list")?;
            before[start + 1..end]
                .split(',')
                .map(unquote)
                .collect::<Vec<_>>()
        } else {
            schema.clone()
        };
        if columns.is_empty() {
            return Err("Missing NPC table schema".into());
        }
        for values in tuples(&line[at + 6..])? {
            if values.len() != columns.len() {
                return Err("NPC column/value mismatch".into());
            }
            let row = columns.iter().cloned().zip(values).collect::<Row>();
            if row.len() != columns.len() {
                return Err("Duplicate NPC column".into());
            }
            result.push(row);
        }
    }
    if result.is_empty() {
        return Err(format!("Missing {table} NPC records").into());
    }
    Ok(result)
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Npc {
    pub id: u32,
    pub name: String,
    pub look: u32,
    pub map: u32,
    pub x: u32,
    pub y: u32,
    pub kind: u32,
}
fn native(row: &Row) -> Result<Npc> {
    if row.get("mapid") == Some(&Value::Null) {
        return Ok(Npc {
            id: n(row, "id")?,
            name: text(&row["name"]),
            look: 0,
            map: 0,
            x: 0,
            y: 0,
            kind: 0,
        });
    }
    Ok(Npc {
        id: n(row, "id")?,
        name: text(&row["name"]),
        look: n(row, "lookface")?,
        map: n(row, "mapid")?,
        x: n(row, "cellx")?,
        y: n(row, "celly")?,
        kind: n(row, "type")?,
    })
}
fn npcs(bytes: &[u8], table: &str, fields: [&str; 7]) -> Result<Vec<Npc>> {
    catalog(bytes, table)?
        .iter()
        .map(|r| {
            Ok(Npc {
                id: n(r, fields[0])?,
                name: r.get(fields[1]).map(text).unwrap_or_default(),
                look: n(r, fields[2])?,
                map: n(r, fields[3])?,
                x: n(r, fields[4])?,
                y: n(r, fields[5])?,
                kind: n(r, fields[6])?,
            })
        })
        .collect()
}
fn paths<'a>(args: &'a [OsString], usage: &str) -> Result<(&'a Path, &'a Path, &'a Path)> {
    if args.len() != 3 {
        return Err(usage.to_owned().into());
    }
    Ok((
        Path::new(&args[0]),
        Path::new(&args[1]),
        Path::new(&args[2]),
    ))
}
pub fn review(args: &[OsString]) -> Result<()> {
    let (root, source, output) = paths(
        args,
        "review-market <repo> <snapshot-directory> <new-private-review>",
    )?;
    if output.exists() {
        return Err("Use a new Market review directory".into());
    }
    let current = read(&source.join("cq.sql"))?;
    let redux_path = root.join("references/conquer/emulators/Redux 3.05/Nov_16_Backup.sql");
    let redux_sql = read(&redux_path)?;
    let older_path = root.join("references/conquer/emulators/ConquerServer/conquerserver.sql");
    let older_sql = read(&older_path)?;
    let later_path =
        root.join("references/felixco/monster-reference-5721/Database/PostgreSql/defaults.sql");
    let later_sql = read(&later_path)?;
    let live = catalog(&current, "cq_npc")?
        .iter()
        .map(native)
        .collect::<Result<Vec<_>>>()?;
    let redux = npcs(
        &redux_sql,
        "npcs",
        ["uid", "name", "mesh", "map", "x", "y", "type"],
    )?;
    let older = npcs(
        &older_sql,
        "npc",
        ["uid", "name", "type", "mapid", "x", "y", "facing"],
    )?;
    let later = catalog(&later_sql, "npcs")?
        .iter()
        .map(native)
        .collect::<Result<Vec<_>>>()?;
    let mut rows = Vec::new();
    for npc in live.iter().filter(|n| n.map == 1036) {
        let refs = |data: &[Npc]| {
            data.iter()
                .filter(|n| n.id == npc.id)
                .cloned()
                .collect::<Vec<_>>()
        };
        let models = |data: &[Npc]| {
            data.iter()
                .filter(|n| n.map == 1036 && n.look / 10 == npc.look / 10)
                .cloned()
                .collect::<Vec<_>>()
        };
        rows.push(serde_json::json!({"native":npc,"redux":refs(&redux),"older":refs(&older),"later5721":refs(&later),"reduxByModel":models(&redux),"olderByModel":models(&older),"laterByModel":models(&later)}));
    }
    fs::create_dir(output)?;
    fs::write(
        output.join("review.json"),
        serde_json::to_vec_pretty(&rows)?,
    )?;
    fs::write(
        output.join("sources.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"snapshot":sha(&current),"redux":sha(&redux_sql),"older":sha(&older_sql),"later5721":sha(&later_sql)}),
        )?,
    )?;
    let mut report = String::from(
        "# Market NPC placement comparison\n\nOnly native Market records are listed. References do not authorize new NPCs or quest changes.\n\n| ID | Native name | Native position / mesh | Redux position / mesh | Older source | 5721 position / mesh |\n| --- | --- | --- | --- | --- | --- |\n",
    );
    for row in &rows {
        let npc: Npc = serde_json::from_value(row["native"].clone())?;
        let label = |field: &str| -> Result<String> {
            let list: Vec<Npc> = serde_json::from_value(row[field].clone())?;
            Ok(list
                .iter()
                .map(|n| format!("{}:({},{}) / {}", n.map, n.x, n.y, n.look))
                .collect::<Vec<_>>()
                .join("; "))
        };
        report += &format!(
            "| {} | {} | ({},{}) / {} | {} | {} | {} |\n",
            npc.id,
            npc.name,
            npc.x,
            npc.y,
            npc.look,
            label("redux")?,
            label("older")?,
            label("later5721")?
        );
    }
    fs::write(output.join("review.md"), report)?;
    println!("Reviewed {} Market NPCs; no changes applied", rows.len());
    Ok(())
}
#[derive(Serialize, Deserialize)]
struct Change {
    before: Npc,
    after: Npc,
    evidence: String,
}
#[derive(Serialize, Deserialize)]
struct Plan {
    schema: u32,
    sources: serde_json::Value,
    entries: Vec<Change>,
    unresolved: Vec<u32>,
}
fn position(npc: &Npc) -> (u32, u32, u32) {
    (npc.map, npc.x, npc.y)
}
fn matching(value: &serde_json::Value, key: &str, npc: &Npc) -> Result<Vec<Npc>> {
    let rows: Vec<Npc> = serde_json::from_value(value[key].clone())?;
    Ok(rows
        .into_iter()
        .filter(|n| n.id == npc.id && n.look / 10 == npc.look / 10 && n.map > 0)
        .collect())
}
fn choose(row: &serde_json::Value, before: &Npc) -> Result<Option<(Npc, String)>> {
    let primary = matching(row, "redux", before)?;
    let older = matching(row, "older", before)?;
    let later = matching(row, "later5721", before)?;
    if primary.len() == 1 {
        return Ok(Some((
            primary[0].clone(),
            "Redux ID and model; takes precedence over later relocations and 5017 differences"
                .into(),
        )));
    }
    if primary.is_empty()
        && older.len() == 1
        && later.len() == 1
        && position(&older[0]) == position(&later[0])
    {
        return Ok(Some((older[0].clone(),"5017 and 5721 agree on ID, model and location; no matching Redux identity; inferred stable 5065 placement".into())));
    }
    Ok(None)
}
pub fn plan(args: &[OsString]) -> Result<()> {
    let (_root, review, output) = paths(
        args,
        "plan-market <repo> <review-directory> <new-plan.json>",
    )?;
    if output.exists() {
        return Err("Preserve the reviewed Market plan".into());
    }
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&read(&review.join("review.json"))?)?;
    let mut entries = Vec::new();
    let mut unresolved = Vec::new();
    for row in &rows {
        let before: Npc = serde_json::from_value(row["native"].clone())?;
        let selected = choose(row, &before)?;
        if let Some((target, evidence)) = selected {
            let mut after = before.clone();
            after.map = target.map;
            after.x = target.x;
            after.y = target.y;
            entries.push(Change {
                before,
                after,
                evidence,
            });
        } else {
            unresolved.push(before.id);
        }
    }
    let sources = serde_json::from_slice(&read(&review.join("sources.json"))?)?;
    let plan = Plan {
        schema: 1,
        sources,
        entries,
        unresolved,
    };
    fs::write(output, serde_json::to_vec_pretty(&plan)?)?;
    println!(
        "Market plan: {} supported identities; {} unresolved; inspect before patch generation",
        plan.entries.len(),
        plan.unresolved.len()
    );
    Ok(())
}
fn load_plan(root: &Path) -> Result<(Plan, Vec<u8>)> {
    let bytes = read(&root.join("tools/server-lab/market-npcs.json"))?;
    let plan: Plan = serde_json::from_slice(&bytes)?;
    if plan.schema != 1 {
        return Err("Unexpected Market plan schema".into());
    }
    let mut ids = std::collections::BTreeSet::new();
    for entry in &plan.entries {
        if !ids.insert(entry.before.id)
            || entry.before.id != entry.after.id
            || entry.before.look != entry.after.look
            || entry.before.name != entry.after.name
            || entry.before.kind != entry.after.kind
            || entry.before.map != 1036
        {
            return Err("Market dictionary changes identity/behavior or repeats an NPC".into());
        }
    }
    for (key, path) in [
        (
            "redux",
            "references/conquer/emulators/Redux 3.05/Nov_16_Backup.sql",
        ),
        (
            "older",
            "references/conquer/emulators/ConquerServer/conquerserver.sql",
        ),
        (
            "later5721",
            "references/felixco/monster-reference-5721/Database/PostgreSql/defaults.sql",
        ),
    ] {
        if plan.sources[key] != sha(&read(&root.join(path))?) {
            return Err("Market reference digest changed; repeat review".into());
        }
    }
    Ok((plan, bytes))
}
fn key_rows(bytes: &[u8]) -> Result<BTreeMap<u32, Row>> {
    let mut result = BTreeMap::new();
    for row in catalog(bytes, "cq_npc")? {
        if result.insert(n(&row, "id")?, row).is_some() {
            return Err("Duplicate native NPC identity".into());
        }
    }
    Ok(result)
}
fn apply_row(row: &mut Row, change: &Change) -> Result<bool> {
    let current = native(row)?;
    if current.look / 10 != change.before.look / 10 || current.kind != change.before.kind {
        return Err(format!("NPC identity changed: {}", current.id).into());
    }
    if position(&current) == position(&change.after) {
        return Ok(false);
    }
    if position(&current) != position(&change.before) {
        return Err(format!("NPC location changed since review: {}", current.id).into());
    }
    for (key, value) in [
        ("mapid", change.after.map),
        ("cellx", change.after.x),
        ("celly", change.after.y),
    ] {
        row.insert(key.into(), Value::Bytes(value.to_string().into_bytes()));
    }
    Ok(true)
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}
fn predicate(row: &Row) -> Result<String> {
    let mut terms = Vec::new();
    for (key, value) in row {
        if !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err("Invalid NPC column".into());
        }
        terms.push(match value {
            Value::Null => format!("`{key}` IS NULL"),
            Value::Bytes(bytes) if matches!(key.as_str(), "name" | "datastr") => {
                format!("HEX(`{key}`)='{}'", hex(bytes))
            }
            Value::Bytes(bytes) => {
                let value = std::str::from_utf8(bytes)?.parse::<i64>()?;
                format!("`{key}`={value}")
            }
        });
    }
    Ok(terms.join(" AND "))
}
pub fn patch(args: &[OsString]) -> Result<()> {
    let (root, source, output) = paths(
        args,
        "patch-market <repo> <verified-snapshot-directory> <new-patch-directory>",
    )?;
    if output.exists() {
        return Err("Use a new Market patch directory".into());
    }
    let (plan, plan_bytes) = load_plan(root)?;
    let dump = read(&source.join("cq.sql"))?;
    let snapshot: serde_json::Value =
        serde_json::from_slice(&read(&source.join("snapshot.json"))?)?;
    let identity = snapshot["files"]
        .as_array()
        .ok_or("Missing snapshot file list")?
        .iter()
        .find(|f| f["path"] == "cq.sql")
        .ok_or("Missing snapshot SQL identity")?;
    if identity["sha256"] != sha(&dump)
        || snapshot["serverSha256"]
            != "38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351"
    {
        return Err("Native Market snapshot identity mismatch".into());
    }
    let rows = key_rows(&dump)?;
    let mut before_sql = String::from("USE cq;\n");
    let mut after_sql = before_sql.clone();
    let mut sql = before_sql.clone();
    let mut changes = Vec::new();
    for entry in &plan.entries {
        let before = rows
            .get(&entry.before.id)
            .ok_or("Reviewed NPC is missing")?;
        let mut after = before.clone();
        let changed = apply_row(&mut after, entry)?;
        before_sql += &format!(
            "SELECT COUNT(*) FROM cq_npc WHERE {};\n",
            predicate(before)?
        );
        after_sql += &format!(
            "SELECT COUNT(*) FROM cq_npc WHERE {};\n",
            predicate(&after)?
        );
        if changed {
            sql += &format!(
                "UPDATE cq_npc SET mapid={},cellx={},celly={} WHERE {};\n",
                entry.after.map,
                entry.after.x,
                entry.after.y,
                predicate(before)?
            );
            changes.push(serde_json::json!({"id":entry.before.id,"before":native(before)?,"after":native(&after)?,"evidence":entry.evidence}));
        }
    }
    fs::create_dir(output)?;
    for (name, bytes) in [
        ("preconditions.sql", before_sql.as_bytes()),
        ("postconditions.sql", after_sql.as_bytes()),
        ("patch.sql", sql.as_bytes()),
    ] {
        fs::write(output.join(name), bytes)?;
    }
    fs::write(
        output.join("changes.json"),
        serde_json::to_vec_pretty(&changes)?,
    )?;
    fs::write(
        output.join("manifest.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"schema":1,"patchKind":"market-npc-placement","rows":changes.len(),"checks":plan.entries.len(),"resources":[],"insertedActionIds":[],"patchSha256":sha(sql.as_bytes()),"preconditionsSha256":sha(before_sql.as_bytes()),"postconditionsSha256":sha(after_sql.as_bytes()),"marketPlanSha256":sha(&plan_bytes)}),
        )?,
    )?;
    println!(
        "Market patch: {} coordinate/map changes; {} full-row checks; NPC scripts, models and player data retained",
        changes.len(),
        plan.entries.len()
    );
    Ok(())
}
pub(crate) fn verify_changes(root: &Path, original: &[u8], after: &[u8]) -> Result<()> {
    let (plan, _) = load_plan(root)?;
    let mut expected = key_rows(original)?;
    for entry in &plan.entries {
        apply_row(
            expected
                .get_mut(&entry.before.id)
                .ok_or("Missing reviewed NPC")?,
            entry,
        )?;
    }
    if expected != key_rows(after)? {
        return Err("NPC patch changed unsupported rows or non-placement fields".into());
    }
    Ok(())
}
pub fn check_maps(args: &[OsString]) -> Result<()> {
    let (root, source, output) = paths(
        args,
        "check-market-maps <repo> <plan-json> <new-private-report.json>",
    )?;
    if output.exists() {
        return Err("Use a new Market map report".into());
    }
    let (plan, canonical) = load_plan(root)?;
    if read(source)? != canonical {
        return Err("Check the canonical reviewed Market plan".into());
    }
    let mut assets = crate::assets::Assets::open(&root.join("assets/5065"))?;
    let catalog = sandbox_data::map::GameMapCatalog::parse(&assets.read("ini/GameMap.dat")?)?;
    let server_bytes =
        read(&root.join("references/conquer/TQServer/GameServer/map/map/street.DMap"))?;
    let server_market = sandbox_data::map::DMap::parse(&server_bytes)?;
    let mut maps = BTreeMap::new();
    let mut results = Vec::new();
    for entry in &plan.entries {
        let target = &entry.after;
        if let std::collections::btree_map::Entry::Vacant(slot) = maps.entry(target.map) {
            let record = catalog
                .get(target.map)
                .ok_or("Reviewed map absent from original client")?;
            slot.insert(sandbox_data::map::DMap::parse(
                &assets.read(record.dmap_path.as_str())?,
            )?);
        }
        let map = &maps[&target.map];
        let cell = map
            .cell(target.x, target.y)
            .ok_or("Reviewed NPC outside original map dimensions")?;
        let adjacent = (target.x.saturating_sub(2)..=target.x.saturating_add(2)).any(|x| {
            (target.y.saturating_sub(2)..=target.y.saturating_add(2))
                .any(|y| map.cell(x, y).is_some_and(|c| c.access == 0))
        });
        let server_cell = if target.map == 1036 {
            server_market.cell(target.x, target.y)
        } else {
            None
        };
        results.push(serde_json::json!({"id":target.id,"map":target.map,"x":target.x,"y":target.y,"width":map.width,"height":map.height,"cellAccess":cell.access,"nearbyWalkableCell":adjacent,"serverMarketAccess":server_cell.map(|c|c.access)}));
    }
    let market = &maps[&1036];
    let overlap_width = market.width.min(server_market.width);
    let overlap_height = market.height.min(server_market.height);
    let (mut different_cells, mut different_walkability) = (0u64, 0u64);
    for y in 0..overlap_height {
        for x in 0..overlap_width {
            let a = market.cell(x, y).ok_or("Missing client overlap cell")?;
            let b = server_market
                .cell(x, y)
                .ok_or("Missing server overlap cell")?;
            different_cells += u64::from(a != b);
            different_walkability += u64::from((a.access == 0) != (b.access == 0));
        }
    }
    let comparison = serde_json::json!({"clientDimensions":[market.width,market.height],"serverDimensions":[server_market.width,server_market.height],"comparedOverlapDimensions":[overlap_width,overlap_height],"differentOverlapCells":different_cells,"differentOverlapWalkability":different_walkability,"serverDMapSha256":sha(&server_bytes)});
    fs::write(
        output,
        serde_json::to_vec_pretty(
            &serde_json::json!({"placements":results,"marketCollisionComparison":comparison}),
        )?,
    )?;
    println!(
        "Verified {} reviewed placements inside {} original maps; walkability is reported separately",
        results.len(),
        maps.len()
    );
    Ok(())
}
pub fn check_spawns(args: &[OsString]) -> Result<()> {
    let (root, source, output) = paths(
        args,
        "check-market-spawns <repo> <snapshot-directory> <new-private-report.json>",
    )?;
    if output.exists() {
        return Err("Use a new spawn report".into());
    }
    let sql = read(&source.join("cq.sql"))?;
    let mut assets = crate::assets::Assets::open(&root.join("assets/5065"))?;
    let catalog = sandbox_data::map::GameMapCatalog::parse(&assets.read("ini/GameMap.dat")?)?;
    let record = catalog.get(1036).ok_or("Market map missing")?;
    let map = sandbox_data::map::DMap::parse(&assets.read(record.dmap_path.as_str())?)?;
    let mut players = Vec::new();
    for row in catalog_rows(&sql)? {
        if n(&row, "recordmap_id")? == 1036 {
            let x = n(&row, "recordx")?;
            let y = n(&row, "recordy")?;
            players.push(serde_json::json!({"id":n(&row,"id")?,"x":x,"y":y,"walkableInOriginalMarket":map.cell(x,y).is_some_and(|c|c.access==0)}));
        }
    }
    fs::write(output, serde_json::to_vec_pretty(&players)?)?;
    println!(
        "Checked {} saved Market player positions without modifying characters",
        players.len()
    );
    Ok(())
}
fn catalog_rows(bytes: &[u8]) -> Result<Vec<Row>> {
    catalog(bytes, "cq_user")
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Relocation {
    pub id: u32,
    pub account: u32,
    pub map: u32,
    pub old_x: u32,
    pub old_y: u32,
    pub new_x: u32,
    pub new_y: u32,
    pub anchor_npc: u32,
}
fn users(bytes: &[u8]) -> Result<BTreeMap<u32, Row>> {
    let mut result = BTreeMap::new();
    for row in catalog(bytes, "cq_user")? {
        if result.insert(n(&row, "id")?, row).is_some() {
            return Err("Duplicate player ID".into());
        }
    }
    Ok(result)
}
pub(crate) fn relocations(root: &Path, sql: &[u8]) -> Result<Vec<Relocation>> {
    let (plan, _) = load_plan(root)?;
    let mut assets = crate::assets::Assets::open(&root.join("assets/5065"))?;
    let catalog = sandbox_data::map::GameMapCatalog::parse(&assets.read("ini/GameMap.dat")?)?;
    let record = catalog.get(1036).ok_or("Original Market missing")?;
    let map = sandbox_data::map::DMap::parse(&assets.read(record.dmap_path.as_str())?)?;
    let mut result = Vec::new();
    for (id, row) in users(sql)? {
        if n(&row, "recordmap_id")? != 1036 {
            continue;
        }
        let x = n(&row, "recordx")?;
        let y = n(&row, "recordy")?;
        if map.cell(x, y).is_some_and(|c| c.access == 0) {
            continue;
        }
        if id != 4983955 || n(&row, "account_id")? != 3 {
            return Err("Another saved Market character needs explicit position review".into());
        }
        let anchor = plan
            .entries
            .iter()
            .filter(|e| e.before.map == 1036 && e.after.map == 1036 && e.before.kind != 16)
            .min_by_key(|e| {
                (
                    x.abs_diff(e.before.x).max(y.abs_diff(e.before.y)),
                    e.before.id,
                )
            })
            .ok_or("Missing safe Market anchor")?;
        let desired_x = i64::from(anchor.after.x) + i64::from(x) - i64::from(anchor.before.x);
        let desired_y = i64::from(anchor.after.y) + i64::from(y) - i64::from(anchor.before.y);
        let mut target = None;
        'search: for radius in 0i64..=18 {
            for px in desired_x - radius..=desired_x + radius {
                for py in desired_y - radius..=desired_y + radius {
                    if px < 0 || py < 0 {
                        continue;
                    }
                    let (px, py) = (px as u32, py as u32);
                    if map.cell(px, py).is_some_and(|c| c.access == 0)
                        && !plan
                            .entries
                            .iter()
                            .any(|e| position(&e.after) == (1036, px, py))
                    {
                        target = Some((px, py));
                        break 'search;
                    }
                }
            }
        }
        let (new_x, new_y) = target.ok_or("No verified nearby Market spawn tile")?;
        result.push(Relocation {
            id,
            account: 3,
            map: 1036,
            old_x: x,
            old_y: y,
            new_x,
            new_y,
            anchor_npc: anchor.before.id,
        });
    }
    Ok(result)
}
pub(crate) type RelocationSql = (Vec<Relocation>, String, String, String);
pub(crate) fn relocation_sql(root: &Path, sql: &[u8]) -> Result<RelocationSql> {
    let moves = relocations(root, sql)?;
    let rows = users(sql)?;
    let (mut before, mut after, mut updates) = (String::new(), String::new(), String::new());
    for r in &moves {
        let row = &rows[&r.id];
        let name = match &row["name"] {
            Value::Bytes(b) => hex(b),
            _ => return Err("Missing requested player name".into()),
        };
        let base = format!(
            "id={} AND account_id={} AND HEX(name)='{}' AND recordmap_id={}",
            r.id, r.account, name, r.map
        );
        let old = format!("{base} AND recordx={} AND recordy={}", r.old_x, r.old_y);
        let new = format!("{base} AND recordx={} AND recordy={}", r.new_x, r.new_y);
        before += &format!("SELECT COUNT(*) FROM cq_user WHERE {old};\n");
        after += &format!("SELECT COUNT(*) FROM cq_user WHERE {new};\n");
        updates += &format!(
            "UPDATE cq_user SET recordx={},recordy={} WHERE {old};\n",
            r.new_x, r.new_y
        );
    }
    Ok((moves, before, after, updates))
}
pub(crate) fn verify_player_changes(
    root: &Path,
    original: &[u8],
    after: &[u8],
    declared: &serde_json::Value,
) -> Result<usize> {
    let expected_moves = relocations(root, original)?;
    let moves: Vec<Relocation> = if declared.is_null() {
        Vec::new()
    } else {
        serde_json::from_value(declared.clone())?
    };
    if moves != expected_moves {
        return Err("Market player repair differs from the bounded original-map migration".into());
    }
    let mut expected = users(original)?;
    for r in &moves {
        let row = expected
            .get_mut(&r.id)
            .ok_or("Requested Market character missing")?;
        row.insert(
            "recordx".into(),
            Value::Bytes(r.new_x.to_string().into_bytes()),
        );
        row.insert(
            "recordy".into(),
            Value::Bytes(r.new_y.to_string().into_bytes()),
        );
    }
    if expected != users(after)? {
        return Err("Market migration changed player data beyond reviewed position fields".into());
    }
    Ok(moves.len())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sql_rows_keep_quoted_bytes_hex_null_and_multiple_tuples() {
        let data=b"CREATE TABLE `npc` (\n `id` int,\n `name` blob,\n `x` int\n);\nINSERT INTO `npc` VALUES (1,'a,b)\\\'c',001),(2,0xCEDE,2),(3,NULL,3);";
        let r = catalog(data, "npc").unwrap();
        assert_eq!(n(&r[0], "x").unwrap(), 1);
        assert_eq!(r[0]["name"], Value::Bytes(b"a,b)'c".to_vec()));
        assert_eq!(r[1]["name"], Value::Bytes(vec![0xce, 0xde]));
        assert_eq!(r[2]["name"], Value::Null);
        assert!(tuples(b"(1,'broken)").is_err());
        assert!(tuples(b"(1,2);ignored").is_err());
    }
    #[test]
    fn later_relocation_cannot_override_primary_and_id_reuse_is_rejected() {
        let original = Npc {
            id: 44,
            name: "Warehouseman".into(),
            look: 87,
            map: 1036,
            x: 263,
            y: 241,
            kind: 3,
        };
        let mut primary = original.clone();
        primary.x = 182;
        primary.y = 180;
        let mut later = original.clone();
        later.x = 300;
        let row = serde_json::json!({"redux":[primary],"older":[],"later5721":[later]});
        assert_eq!(choose(&row, &original).unwrap().unwrap().0.x, 182);
        let mut reused = original.clone();
        reused.look = 417;
        let row = serde_json::json!({"redux":[reused],"older":[],"later5721":[]});
        assert!(choose(&row, &original).unwrap().is_none());
    }
    #[test]
    fn uncorroborated_later_only_npc_is_not_imported() {
        let npc = Npc {
            id: 1550,
            name: "native".into(),
            look: 140,
            map: 1036,
            x: 263,
            y: 249,
            kind: 2,
        };
        let row = serde_json::json!({"redux":[],"older":[],"later5721":[npc]});
        assert!(choose(&row, &npc).unwrap().is_none());
        let row = serde_json::json!({"redux":[],"older":[npc],"later5721":[npc]});
        assert!(choose(&row, &npc).unwrap().is_some());
    }
}
