//! SQL-first runtime baseline. The frozen imported server remains an independent reference.
use crate::Result;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::{collections::BTreeMap, ffi::OsString, fs, path::Path};

pub fn unpack(args: &[OsString]) -> Result<()> {
    if args.len() != 3 {
        return Err("unpack-vm-export <repo> <snapshot.zip> <new-private-directory>".into());
    }
    let repo = Path::new(&args[0]).canonicalize()?;
    let archive = Path::new(&args[1]);
    let output = Path::new(&args[2]);
    if output.exists()
        || !output
            .parent()
            .ok_or("Missing output parent")?
            .canonicalize()?
            .starts_with(repo.join("private-validation").canonicalize()?)
    {
        return Err("Use a new private snapshot directory".into());
    }
    let receipt: serde_json::Value =
        serde_json::from_slice(&fs::read(archive.with_extension("receipt.json"))?)?;
    if receipt["authenticated"] != true
        || receipt["peer"] != "10.50.65.2"
        || receipt["sha256"] != digest(&fs::read(archive)?)
    {
        return Err("Snapshot transport receipt mismatch".into());
    }
    let mut zip = zip::ZipArchive::new(fs::File::open(archive)?)?;
    if zip.len() > 16 {
        return Err("Too many native snapshot entries".into());
    }
    let allowed = [
        "cq.sql",
        "counts.tsv",
        "monster-details.tsv",
        "generators.tsv",
        "maps.tsv",
        "actions.tsv",
        "Cn_Res.ini",
        "StrRes.ini",
        "native-lab-settings.json",
        "snapshot.json",
    ];
    let mut files = BTreeMap::new();
    let mut total = 0u64;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let name = entry.name()?.into_owned();
        total = total
            .checked_add(entry.size())
            .ok_or("Snapshot size overflow")?;
        if !allowed.contains(&name.as_str())
            || entry.size() > 128 * 1024 * 1024
            || total > 256 * 1024 * 1024
            || entry.unix_mode().is_some_and(|m| m & 0o170000 == 0o120000)
        {
            return Err("Unexpected native snapshot entry".into());
        }
        let mut bytes = Vec::new();
        entry
            .by_ref()
            .take(128 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 != entry.size() || files.insert(name, bytes).is_some() {
            return Err("Duplicate or truncated snapshot entry".into());
        }
    }
    let manifest: serde_json::Value = serde_json::from_slice(
        files
            .get("snapshot.json")
            .ok_or("Missing snapshot manifest")?,
    )?;
    if manifest["schema"] != 1
        || manifest["serverSha256"]
            != "38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351"
        || manifest["preservesPlayerData"] != true
    {
        return Err("Native snapshot identity mismatch".into());
    }
    let entries = manifest["files"]
        .as_array()
        .ok_or("Missing snapshot identities")?;
    if entries.len() + 1 != files.len() {
        return Err("Snapshot manifest file count mismatch".into());
    }
    let mut seen = std::collections::BTreeSet::new();
    for entry in entries {
        let name = entry["path"].as_str().ok_or("Missing snapshot file path")?;
        let bytes = files.get(name).ok_or("Missing declared snapshot file")?;
        if name == "snapshot.json"
            || !seen.insert(name)
            || entry["sha256"] != digest(bytes)
            || entry["bytes"] != bytes.len()
        {
            return Err("Snapshot file identity mismatch".into());
        }
    }
    fs::create_dir(output)?;
    for (name, bytes) in files {
        fs::write(output.join(name), bytes)?;
    }
    println!(
        "Verified and unpacked {} native snapshot files",
        entries.len()
    );
    Ok(())
}

fn fingerprints(path: &Path) -> Result<BTreeMap<String, (u64, String, String)>> {
    let mut result = BTreeMap::new();
    for line in fs::read_to_string(path)?.lines() {
        let fields = line.split('\t').collect::<Vec<_>>();
        if fields.len() != 4 || fields[2].len() != 64 || fields[3].len() != 64 {
            return Err("Invalid database fingerprint row".into());
        }
        if result
            .insert(
                fields[0].to_owned(),
                (
                    fields[1].parse()?,
                    fields[2].to_owned(),
                    fields[3].to_owned(),
                ),
            )
            .is_some()
        {
            return Err("Duplicate database fingerprint".into());
        }
    }
    if result.is_empty() {
        return Err("Empty database fingerprint".into());
    }
    Ok(result)
}

pub fn finalize(args: &[OsString]) -> Result<()> {
    if !(5..=6).contains(&args.len()) {
        return Err("finalize-server-baseline <repo> <snapshot> <patched-db-test> <roundtrip-test> <new-output> [existing-baseline-for-refresh]".into());
    }
    let repo = Path::new(&args[0]);
    let source = Path::new(&args[1]);
    let patched = Path::new(&args[2]);
    let roundtrip = Path::new(&args[3]);
    let output = Path::new(&args[4]);
    if output.exists() {
        return Err("Preserve the existing baseline; choose a new output".into());
    }
    let original = fingerprints(&patched.join("before.tsv"))?;
    let target = fingerprints(&patched.join("after.tsv"))?;
    let applied = patched.join("applied-patch.json");
    let patch: serde_json::Value = if applied.is_file() {
        serde_json::from_slice(&fs::read(&applied)?)?
    } else {
        serde_json::Value::Null
    };
    let market = patch["patchKind"] == "market-npc-placement";
    let aligned = market && patch["assets"].as_array().is_some_and(|a| !a.is_empty());
    let repairs = if aligned {
        crate::npc_review::verify_player_changes(
            repo,
            &fs::read(source.join("cq.sql"))?,
            &fs::read(patched.join("cq.sql"))?,
            &patch["playerRelocations"],
        )?
    } else {
        0
    };
    let market_digest = if market {
        let digest = digest(&fs::read(repo.join("tools/server-lab/market-npcs.json"))?);
        if patch["marketPlanSha256"] != digest {
            return Err("Market patch plan identity mismatch".into());
        }
        crate::npc_review::verify_changes(
            repo,
            &fs::read(source.join("cq.sql"))?,
            &fs::read(patched.join("cq.sql"))?,
        )?;
        Some(digest)
    } else {
        None
    };
    if original.keys().ne(target.keys())
        || target != fingerprints(&roundtrip.join("before.tsv"))?
        || target != fingerprints(&roundtrip.join("after.tsv"))?
    {
        return Err("SQL baseline round-trip changed database content or schema".into());
    }
    for (table, before) in &original {
        let after = &target[table];
        if before.0 != after.0
            || before.2 != after.2
            || before.1 != after.1
                && if market {
                    table != "cq_npc" && !(repairs > 0 && table == "cq_user")
                } else {
                    !matches!(table.as_str(), "cq_monstertype" | "cq_action")
                }
        {
            return Err(format!("Unexpected baseline mutation in {table}").into());
        }
    }
    let counts = fs::read_to_string(source.join("counts.tsv"))?;
    let mut count = 0;
    for line in counts.lines() {
        let (table, n) = line.split_once('\t').ok_or("Invalid captured count")?;
        if original.get(table).map(|r| r.0) != Some(n.trim().parse()?) {
            return Err("SQL restore differs from captured native table counts".into());
        }
        count += 1;
    }
    if count != original.len() {
        return Err("Captured native table count mismatch".into());
    }
    let snapshot: serde_json::Value =
        serde_json::from_slice(&fs::read(source.join("snapshot.json"))?)?;
    let inherited = if let Some(path) = args.get(5) {
        if applied.is_file() || original != target {
            return Err("A baseline refresh must preserve every captured table unchanged".into());
        }
        let files = payload(Path::new(path))?;
        let manifest: serde_json::Value = serde_json::from_slice(&files["manifest.json"])?;
        verify_refresh_metadata(
            &manifest,
            &snapshot,
            original.get("cq_npc").ok_or("Missing captured NPC table")?,
        )?;
        Some((files, manifest))
    } else {
        None
    };
    for entry in snapshot["files"]
        .as_array()
        .ok_or("Missing captured file identities")?
    {
        let name = entry["path"].as_str().ok_or("Missing captured file name")?;
        if name.contains(['/', '\\'])
            || name == ".."
            || entry["sha256"] != digest(&fs::read(source.join(name))?)
        {
            return Err("Captured snapshot changed after verification".into());
        }
    }
    let sql = fs::read(roundtrip.join("input.sql"))?;
    if !sql.is_ascii() {
        return Err("Expected canonical ASCII baseline SQL".into());
    }
    let settings: serde_json::Value =
        serde_json::from_slice(&fs::read(source.join("native-lab-settings.json"))?)?;
    if settings["disablePunishment"] != true {
        return Err("Requested native punishment setting missing".into());
    }
    fs::create_dir_all(output)?;
    let mut collision_assets = Vec::new();
    if aligned {
        let frozen_bytes = fs::read(repo.join("private-validation/baselines/5065-original.json"))?;
        let frozen: serde_json::Value = serde_json::from_slice(&frozen_bytes)?;
        if patch["marketMapAlignment"]["frozenCorpusManifestSha256"] != digest(&frozen_bytes) {
            return Err("Market collision corpus binding mismatch".into());
        }
        for asset in patch["assets"]
            .as_array()
            .ok_or("Missing collision assets")?
        {
            let path = asset["path"]
                .as_str()
                .ok_or("Missing collision asset name")?;
            safe_map_path(path)?;
            let frozen_entry = frozen["files"]
                .as_object()
                .ok_or("Missing frozen corpus files")?
                .iter()
                .find(|(p, _)| p.eq_ignore_ascii_case(path))
                .map(|(_, v)| v)
                .ok_or("Collision asset absent from frozen corpus")?;
            let source_file = patched.join("assets").join(path);
            let bytes = fs::read(source_file)?;
            if asset["afterSha256"] != digest(&bytes) || frozen_entry["sha256"] != digest(&bytes) {
                return Err("Market asset differs from tested/frozen bytes".into());
            }
            let file = output.join("assets").join(path);
            fs::create_dir_all(file.parent().ok_or("Missing baseline asset parent")?)?;
            fs::write(file, &bytes)?;
            collision_assets
                .push(serde_json::json!({"path":path,"bytes":bytes.len(),"sha256":digest(&bytes)}));
        }
    }
    if let Some((files, manifest)) = &inherited {
        for asset in manifest["assets"].as_array().into_iter().flatten() {
            let path = asset["path"]
                .as_str()
                .ok_or("Missing retained asset path")?;
            let key = format!("assets/{path}");
            let file = output.join(&key);
            fs::create_dir_all(file.parent().ok_or("Missing retained asset parent")?)?;
            fs::write(file, &files[&key])?;
            collision_assets.push(asset.clone());
        }
    }
    let mut files = serde_json::Map::new();
    for (name, bytes) in [
        ("cq.sql", sql),
        ("Cn_Res.ini", fs::read(source.join("Cn_Res.ini"))?),
        ("StrRes.ini", fs::read(source.join("StrRes.ini"))?),
        (
            "native-lab-settings.json",
            serde_json::to_vec_pretty(&settings)?,
        ),
    ] {
        files.insert(
            name.into(),
            serde_json::json!({"sha256":digest(&bytes),"bytes":bytes.len()}),
        );
        fs::write(output.join(name), bytes)?;
    }
    let mut manifest = serde_json::json!({"schema":1,"serverSha256":snapshot["serverSha256"],"capturedUtc":snapshot["capturedUtc"],"sourceSnapshotSha256":digest(&fs::read(source.join("snapshot.json"))?),"sqlRoundTripVerified":true,"tableCount":target.len(),"preservesPlayerData":true,"files":files,"tables":target,"canonicalMonsterNamesSha256":digest(&fs::read(repo.join("tools/localization/monster-names.json"))?),"marketNpcPositionsSha256":market_digest,"assets":collision_assets,"marketMapAlignment":patch["marketMapAlignment"],"marketMapAlignmentPending":market && !aligned,"playerPositionRepairCount":repairs,"playerPositionRepairPending":false});
    if let Some((files, previous)) = &inherited {
        if previous["canonicalMonsterNamesSha256"] != manifest["canonicalMonsterNamesSha256"] {
            return Err("Review changed monster dictionary before refreshing".into());
        }
        for key in ["marketNpcPositionsSha256", "marketMapAlignment"] {
            manifest[key] = previous[key].clone();
        }
        manifest["refreshedFromManifestSha256"] = digest(&files["manifest.json"]).into();
        manifest["snapshotPreservedWithoutPatches"] = true.into();
    }
    fs::write(
        output.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    println!(
        "Finalized SQL-first baseline: {} tables round-trip verified; player data preserved",
        original.len()
    );
    Ok(())
}

fn verify_refresh_metadata(
    previous: &serde_json::Value,
    snapshot: &serde_json::Value,
    npc_fingerprint: &(u64, String, String),
) -> Result<()> {
    if previous["marketMapAlignmentPending"] == true
        || previous["playerPositionRepairPending"] == true
        || previous["tables"]["cq_npc"] != serde_json::to_value(npc_fingerprint)?
        || previous["assets"] != snapshot["assets"]
    {
        return Err("Review changed NPC placement or live map overlay before refreshing".into());
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Make native GBK dumps ASCII SQL without re-encoding database string bytes.
fn ascii_sql(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut output = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"--") {
            let end = bytes[i..]
                .iter()
                .position(|&b| b == b'\n')
                .map(|n| i + n + 1)
                .unwrap_or(bytes.len());
            if bytes[i..end].is_ascii() {
                output.extend_from_slice(&bytes[i..end]);
            } else {
                output.extend_from_slice(
                    b"-- Native non-ASCII comment omitted; data literals are preserved.\n",
                );
            }
            i = end;
            continue;
        }
        if bytes[i] == b'\'' {
            let start = i;
            i += 1;
            let mut decoded = Vec::new();
            let mut closed = false;
            while i < bytes.len() {
                let b = bytes[i];
                i += 1;
                if b == b'\'' {
                    if i < bytes.len() && bytes[i] == b'\'' {
                        decoded.push(b'\'');
                        i += 1;
                        continue;
                    }
                    closed = true;
                    break;
                }
                if b == b'\\' {
                    let escaped = *bytes.get(i).ok_or("Truncated native SQL escape")?;
                    i += 1;
                    match escaped {
                        b'0' => decoded.push(0),
                        b'n' => decoded.push(b'\n'),
                        b'r' => decoded.push(b'\r'),
                        b't' => decoded.push(b'\t'),
                        b'b' => decoded.push(8),
                        b'Z' => decoded.push(26),
                        b'%' | b'_' => {
                            decoded.push(b'\\');
                            decoded.push(escaped)
                        }
                        other => decoded.push(other),
                    }
                } else {
                    decoded.push(b);
                }
            }
            if !closed {
                return Err("Unterminated native SQL literal".into());
            }
            if bytes[start..i].is_ascii() {
                output.extend_from_slice(&bytes[start..i]);
            } else {
                output.extend_from_slice(b"0x");
                for b in decoded {
                    output.extend_from_slice(format!("{b:02X}").as_bytes());
                }
            }
            continue;
        }
        if !bytes[i].is_ascii() {
            return Err("Non-ASCII SQL identifier or unrecognized native dump encoding".into());
        }
        output.push(bytes[i]);
        i += 1;
    }
    Ok(output)
}

pub fn normalize(args: &[OsString]) -> Result<()> {
    if args.len() != 2 {
        return Err("normalize-server-sql <native-dump.sql> <new-ascii.sql>".into());
    }
    let input = Path::new(&args[0]);
    let output = Path::new(&args[1]);
    if output.exists() || fs::metadata(input)?.len() > 128 * 1024 * 1024 {
        return Err("Use a bounded dump and a new SQL output".into());
    }
    let bytes = ascii_sql(&fs::read(input)?)?;
    if !bytes.windows(12).any(|b| b == b"CREATE TABLE") {
        return Err("Native SQL has no table definitions".into());
    }
    fs::write(output, &bytes)?;
    println!(
        "Wrote ASCII SQL preserving native string bytes; SHA256 {}",
        digest(&bytes)
    );
    Ok(())
}
const BASELINE_FILES: [&str; 5] = [
    "cq.sql",
    "Cn_Res.ini",
    "StrRes.ini",
    "native-lab-settings.json",
    "manifest.json",
];
pub(crate) fn payload(directory: &Path) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut files = BTreeMap::new();
    for name in BASELINE_FILES {
        let path = directory.join(name);
        let metadata = fs::symlink_metadata(&path)?;
        if !metadata.is_file()
            || metadata.file_type().is_symlink()
            || metadata.len() > 128 * 1024 * 1024
        {
            return Err("Unexpected baseline payload type or size".into());
        }
        files.insert(name.into(), fs::read(path)?);
    }
    let manifest: serde_json::Value = serde_json::from_slice(&files["manifest.json"])?;
    if manifest["schema"] != 1
        || manifest["sqlRoundTripVerified"] != true
        || manifest["preservesPlayerData"] != true
        || manifest["serverSha256"]
            != "38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351"
    {
        return Err("Expected a verified native SQL baseline".into());
    }
    for name in &BASELINE_FILES[..4] {
        if manifest["files"][*name]["sha256"] != digest(&files[*name]) {
            return Err("Baseline payload checksum mismatch".into());
        }
    }
    for asset in manifest["assets"].as_array().into_iter().flatten() {
        let relative = asset["path"]
            .as_str()
            .ok_or("Missing baseline asset path")?;
        safe_map_path(relative)?;
        let key = format!("assets/{relative}");
        let path = directory.join(&key);
        if !path.canonicalize()?.starts_with(directory.canonicalize()?) {
            return Err("Baseline map asset escapes payload directory".into());
        }
        let metadata = fs::symlink_metadata(&path)?;
        if !metadata.is_file()
            || metadata.file_type().is_symlink()
            || metadata.len() > 32 * 1024 * 1024
        {
            return Err("Invalid baseline map asset".into());
        }
        let bytes = fs::read(path)?;
        if asset["sha256"] != digest(&bytes) {
            return Err("Baseline map asset checksum mismatch".into());
        }
        files.insert(key, bytes);
    }
    Ok(files)
}
pub(crate) fn safe_map_path(path: &str) -> Result<()> {
    if !path.starts_with("map/")
        || path.contains(['\\', ':'])
        || path
            .split('/')
            .any(|p| p.is_empty() || p == "." || p == "..")
        || !path.is_ascii()
    {
        return Err("Expected a relative map asset path".into());
    }
    Ok(())
}
pub fn promote(args: &[OsString]) -> Result<()> {
    if args.len() != 2 {
        return Err("promote-server-baseline <repo> <verified-new-baseline-directory>".into());
    }
    let repo = Path::new(&args[0]).canonicalize()?;
    let source = Path::new(&args[1]).canonicalize()?;
    let target = repo.join("server/baseline").canonicalize()?;
    if !source.starts_with(&repo) || !target.starts_with(&repo) || source == target {
        return Err("Use a separate repository-local verified baseline".into());
    }
    let incoming = payload(&source)?;
    let incoming_manifest: serde_json::Value = serde_json::from_slice(&incoming["manifest.json"])?;
    if incoming_manifest["marketMapAlignmentPending"] == true
        || incoming_manifest["playerPositionRepairPending"] == true
    {
        return Err("Complete the Market map/player migration before promotion".into());
    }
    let previous = payload(&target)?;
    let new_digest = digest(&incoming["manifest.json"]);
    let old_digest = digest(&previous["manifest.json"]);
    if new_digest == old_digest {
        println!("Verified baseline is already active; nothing changed");
        return Ok(());
    }
    let history_root = repo
        .join("private-validation/server-baseline")
        .canonicalize()?;
    if !history_root.starts_with(&repo) {
        return Err("Unexpected baseline history root".into());
    }
    let archive = history_root.join(format!("history-{}", &old_digest[..16]));
    if archive.exists() {
        if payload(&archive)? != previous {
            return Err("Existing baseline history differs; preserve both versions".into());
        }
    } else {
        fs::create_dir(&archive)?;
        for (name, bytes) in &previous {
            let path = archive.join(name);
            fs::create_dir_all(path.parent().ok_or("Missing history parent")?)?;
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)?;
            std::io::Write::write_all(&mut file, bytes)?;
            file.sync_all()?;
        }
    }
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    // Publish the manifest last. An interrupted update fails closed on file hashes;
    // the complete previous payload remains available for explicit restoration.
    let mut names = incoming
        .keys()
        .filter(|n| n.as_str() != "manifest.json")
        .cloned()
        .collect::<Vec<_>>();
    names.push("manifest.json".into());
    for name in names {
        let destination = target.join(&name);
        let parent = destination.parent().ok_or("Missing payload parent")?;
        fs::create_dir_all(parent)?;
        if !parent.canonicalize()?.starts_with(&target) {
            return Err("Baseline publication escapes target directory".into());
        }
        let staged = parent.join(format!(
            ".{}.incoming-{suffix}",
            destination
                .file_name()
                .ok_or("Missing payload filename")?
                .to_string_lossy()
        ));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&staged)?;
        std::io::Write::write_all(&mut file, &incoming[&name])?;
        file.sync_all()?;
        drop(file);
        fs::rename(staged, destination)?;
    }
    if payload(&target)? != incoming {
        return Err("Promoted baseline differs from verified source".into());
    }
    println!(
        "Promoted verified SQL baseline; previous version preserved in {}",
        archive.display()
    );
    Ok(())
}

pub(crate) fn apply(repo: &Path, lab: &Path) -> Result<()> {
    let root = repo.join("server/baseline");
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("manifest.json"))?)?;
    if manifest["schema"] != 1
        || manifest["serverSha256"]
            != "38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351"
        || manifest["sqlRoundTripVerified"] != true
        || manifest["marketMapAlignmentPending"] == true
        || manifest["playerPositionRepairPending"] == true
    {
        return Err("Unverified SQL server baseline".into());
    }
    if let Some(expected) = manifest["marketNpcPositionsSha256"].as_str()
        && expected != digest(&fs::read(repo.join("tools/server-lab/market-npcs.json"))?)
    {
        return Err("Market placement dictionary changed after baseline verification".into());
    }
    for name in [
        "cq.sql",
        "Cn_Res.ini",
        "StrRes.ini",
        "native-lab-settings.json",
    ] {
        let bytes = fs::read(root.join(name))?;
        if manifest["files"][name]["sha256"] != digest(&bytes) {
            return Err(format!("Baseline file identity mismatch: {name}").into());
        }
    }
    let server = lab.join("server");
    if manifest["serverSha256"] != digest(&fs::read(server.join("GameServer/MsgServer.exe"))?)
        || manifest["canonicalMonsterNamesSha256"]
            != digest(&fs::read(
                repo.join("tools/localization/monster-names.json"),
            )?)
    {
        return Err("Baseline executable or reviewed name dictionary identity mismatch".into());
    }
    let cq = server.join("MYSQL/data/cq");
    let lab_path = lab.canonicalize()?;
    if cq.exists() {
        if !cq.canonicalize()?.starts_with(&lab_path)
            || fs::symlink_metadata(&cq)?.file_type().is_symlink()
        {
            return Err("Unexpected copied CQ database path".into());
        }
        // Only the newly created, verified disposable copy is removed. Original inputs remain.
        fs::remove_dir_all(&cq)?;
    }
    let destination = server.join("baseline");
    fs::create_dir(&destination)?;
    for name in ["cq.sql", "manifest.json", "native-lab-settings.json"] {
        fs::copy(root.join(name), destination.join(name))?;
    }
    fs::write(
        destination.join("cq.sql.sha256"),
        format!(
            "{}\n",
            manifest["files"]["cq.sql"]["sha256"]
                .as_str()
                .ok_or("Missing SQL digest")?
        ),
    )?;
    for name in ["Cn_Res.ini", "StrRes.ini"] {
        fs::copy(root.join(name), server.join("GameServer/ini").join(name))?;
    }
    let complete = payload(&root)?;
    for (key, bytes) in &complete {
        if let Some(relative) = key.strip_prefix("assets/") {
            safe_map_path(relative)?;
            let path = server.join("GameServer").join(relative);
            fs::create_dir_all(path.parent().ok_or("Missing map parent")?)?;
            if !path
                .parent()
                .ok_or("Missing map parent")?
                .canonicalize()?
                .starts_with(&lab_path)
            {
                return Err("Prepared map asset escapes lab directory".into());
            }
            fs::write(path, bytes)?;
        }
    }
    fs::copy(
        lab.join("source-manifest.json"),
        lab.join("original-source-manifest.json"),
    )?;
    let mut effective = BTreeMap::new();
    crate::baseline::collect(&server, &server, &mut effective)?;
    fs::write(
        lab.join("source-manifest.json"),
        serde_json::to_vec_pretty(&effective)?,
    )?;
    let mut prepared: serde_json::Value =
        serde_json::from_slice(&fs::read(lab.join("PREPARED.json"))?)?;
    prepared["database_mode"] = serde_json::json!(
        "Fresh CQ imported once from hash-verified SQL; existing player data is never reset on startup"
    );
    prepared["sql_baseline"] = serde_json::json!({"manifest_sha256":digest(&fs::read(root.join("manifest.json"))?),"runtime_files":effective.len()});
    prepared["map_overrides"] = manifest["assets"].clone();
    fs::write(
        lab.join("PREPARED.json"),
        serde_json::to_vec_pretty(&prepared)?,
    )?;
    println!(
        "Prepared SQL-first runtime: fresh CQ import required; original database files excluded"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refresh_retains_only_matching_live_map_and_npc_metadata() {
        let fingerprint = (5, "rows".into(), "schema".into());
        let previous = serde_json::json!({"tables":{"cq_npc":fingerprint},"assets":[{"path":"map/map/street.DMap","bytes":12,"sha256":"verified"}]});
        let mut snapshot = serde_json::json!({"assets":previous["assets"]});
        verify_refresh_metadata(&previous, &snapshot, &fingerprint).unwrap();
        snapshot["assets"][0]["sha256"] = "changed".into();
        assert!(verify_refresh_metadata(&previous, &snapshot, &fingerprint).is_err());
        snapshot["assets"] = previous["assets"].clone();
        assert!(
            verify_refresh_metadata(&previous, &snapshot, &(6, "rows".into(), "schema".into()))
                .is_err()
        );
        snapshot["assets"] = serde_json::Value::Null;
        assert!(verify_refresh_metadata(&previous, &snapshot, &fingerprint).is_err());
    }
    #[test]
    fn native_string_bytes_survive_ascii_sql_conversion() {
        let bytes =
            b"-- it's a comment\nINSERT INTO t VALUES ('English', '\xCE\xDE\\n\\\'\\\\');\n";
        assert_eq!(
            ascii_sql(bytes).unwrap(),
            b"-- it's a comment\nINSERT INTO t VALUES ('English', 0xCEDE0A275C);\n"
        );
        assert!(ascii_sql(b"INSERT INTO t VALUES ('unfinished").is_err());
    }
    #[test]
    fn ddl_defaults_and_ascii_escapes_are_preserved() {
        assert_eq!(
            ascii_sql(b"CREATE TABLE t (mate CHAR(15) DEFAULT '\xCE\xDE');").unwrap(),
            b"CREATE TABLE t (mate CHAR(15) DEFAULT 0xCEDE);"
        );
        let text = b"INSERT INTO t VALUES ('King\\'sGuard','A\\\\B','line\\nnext');";
        assert_eq!(ascii_sql(text).unwrap(), text);
    }
}
