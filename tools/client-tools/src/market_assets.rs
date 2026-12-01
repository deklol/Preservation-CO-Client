//! Bind the native Market collision map to the frozen 5065 client, without
//! replacing original references or importing later-patch visual content.
use crate::{
    Result,
    assets::Assets,
    server_baseline::{payload, safe_map_path},
};
use sandbox_data::map::{DMap, GameMapCatalog, MapScene, PuzzleLayout};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn frozen_read(assets: &mut Assets, path: &str, frozen: &Value) -> Result<Vec<u8>> {
    let expected = frozen["files"]
        .as_object()
        .ok_or("Missing frozen client inventory")?
        .iter()
        .find(|(p, _)| p.eq_ignore_ascii_case(path))
        .map(|(_, v)| v)
        .ok_or_else(|| format!("Collision dependency is not a frozen loose file: {path}"))?;
    let bytes = assets.read(path)?;
    if expected["sha256"] != sha(&bytes) {
        return Err(format!("Frozen collision dependency changed: {path}").into());
    }
    Ok(bytes)
}
fn native_case(root: &Path, relative: &str) -> Result<String> {
    safe_map_path(relative)?;
    let mut path = root.to_path_buf();
    let mut names = Vec::new();
    for part in relative.split('/') {
        let matched = if path.is_dir() {
            let mut names = Vec::new();
            for entry in fs::read_dir(&path)? {
                let name = entry?.file_name().to_string_lossy().into_owned();
                if name.eq_ignore_ascii_case(part) {
                    names.push(name);
                }
            }
            if names.len() > 1 {
                return Err("Ambiguous native map path casing".into());
            }
            names.pop()
        } else {
            None
        };
        let name = matched.unwrap_or_else(|| part.into());
        path.push(&name);
        names.push(name);
    }
    Ok(names.join("/"))
}
pub fn build(args: &[OsString]) -> Result<()> {
    if args.len() != 4 {
        return Err(
            "bundle-market-assets <repo> <verified-sql-baseline> <npc-patch> <new-private-bundle>"
                .into(),
        );
    }
    let root = Path::new(&args[0]).canonicalize()?;
    let baseline = Path::new(&args[1]).canonicalize()?;
    let patch = Path::new(&args[2]).canonicalize()?;
    let output = PathBuf::from(&args[3]);
    if !baseline.starts_with(&root)
        || !patch.starts_with(&root)
        || output.exists()
        || !output
            .parent()
            .ok_or("Missing bundle parent")?
            .canonicalize()?
            .starts_with(root.join("private-validation").canonicalize()?)
    {
        return Err("Use repository-local inputs and a new private bundle".into());
    }
    let source = payload(&baseline)?;
    let mut manifest: Value = serde_json::from_slice(&source["manifest.json"])?;
    let mut patch_manifest: Value =
        serde_json::from_slice(&fs::read(patch.join("manifest.json"))?)?;
    let (relocations, player_before, player_after, player_updates) =
        crate::npc_review::relocation_sql(&root, &source["cq.sql"])?;
    if patch_manifest["patchKind"] != "market-npc-placement"
        || patch_manifest["marketPlanSha256"] != manifest["marketNpcPositionsSha256"]
    {
        return Err("SQL baseline and Market patch plan differ".into());
    }
    let frozen_bytes = fs::read(root.join("private-validation/baselines/5065-original.json"))?;
    let frozen: Value = serde_json::from_slice(&frozen_bytes)?;
    let mut assets = Assets::open(&root.join("assets/5065"))?;
    let catalog = GameMapCatalog::parse(&frozen_read(&mut assets, "ini/GameMap.dat", &frozen)?)?;
    let record = catalog
        .get(1036)
        .ok_or("Frozen Market missing from map catalog")?;
    if !record
        .dmap_path
        .as_str()
        .eq_ignore_ascii_case("map/map/street.dmap")
    {
        return Err("Unexpected frozen Market identity".into());
    }
    let dmap_bytes = frozen_read(&mut assets, record.dmap_path.as_str(), &frozen)?;
    let dmap = DMap::parse(&dmap_bytes)?;
    let native_root = root.join("references/conquer/TQServer/GameServer");
    let old_map = fs::read(native_root.join("map/map/street.DMap"))?;
    let old = DMap::parse(&old_map)?;
    if dmap.header != old.header
        || dmap.header[0] != 1004
        || (dmap.width, dmap.height) != (384, 384)
    {
        return Err("Unverified native Market map format/dimensions".into());
    }
    let mut dependencies = BTreeMap::new();
    dependencies.insert(record.dmap_path.as_str().to_owned(), dmap_bytes.clone());
    let puzzle = frozen_read(&mut assets, dmap.puzzle_path.as_str(), &frozen)?;
    PuzzleLayout::parse(&puzzle)?;
    dependencies.insert(dmap.puzzle_path.as_str().to_owned(), puzzle);
    for object in &dmap.scene_objects {
        if !dependencies.contains_key(object.scene_path.as_str()) {
            let bytes = frozen_read(&mut assets, object.scene_path.as_str(), &frozen)?;
            MapScene::parse(&bytes)?;
            dependencies.insert(object.scene_path.as_str().to_owned(), bytes);
        }
    }
    let new_base = output.join("baseline");
    let new_patch = output.join("patch");
    fs::create_dir(&output)?;
    fs::create_dir(&new_base)?;
    fs::create_dir(&new_patch)?;
    for (name, bytes) in &source {
        if name != "manifest.json" {
            let path = new_base.join(name);
            fs::create_dir_all(path.parent().ok_or("Missing payload parent")?)?;
            fs::write(path, bytes)?;
        }
    }
    for name in [
        "patch.sql",
        "preconditions.sql",
        "postconditions.sql",
        "changes.json",
    ] {
        let bytes = fs::read(patch.join(name))?;
        if name.ends_with(".sql") {
            let key = match name {
                "patch.sql" => "patchSha256",
                "preconditions.sql" => "preconditionsSha256",
                _ => "postconditionsSha256",
            };
            if patch_manifest[key] != sha(&bytes) {
                return Err("Market patch SQL digest mismatch".into());
            }
        }
        let mut bytes = bytes;
        if name == "changes.json" {
            let mut changes: Vec<serde_json::Value> = serde_json::from_slice(&bytes)?;
            for relocation in &relocations {
                changes.push(json!({"kind":"player-position-repair","relocation":relocation}));
            }
            bytes = serde_json::to_vec_pretty(&changes)?;
        }
        match name {
            "patch.sql" => bytes.extend_from_slice(player_updates.as_bytes()),
            "preconditions.sql" => bytes.extend_from_slice(player_before.as_bytes()),
            "postconditions.sql" => bytes.extend_from_slice(player_after.as_bytes()),
            _ => {}
        }
        fs::write(new_patch.join(name), bytes)?;
    }
    let mut baseline_assets = Vec::new();
    let mut patch_assets = Vec::new();
    for (relative, bytes) in dependencies {
        let path = native_case(&native_root, &relative)?;
        safe_map_path(&path)?;
        let previous = native_root.join(&path);
        let before = if previous.is_file() {
            Some(sha(&fs::read(previous)?))
        } else {
            None
        };
        for directory in [&new_base, &new_patch] {
            let output = directory.join("assets").join(&path);
            fs::create_dir_all(
                output
                    .parent()
                    .ok_or("Missing collision dependency parent")?,
            )?;
            fs::write(output, &bytes)?;
        }
        baseline_assets.push(json!({"path":path,"bytes":bytes.len(),"sha256":sha(&bytes)}));
        patch_assets.push(json!({"path":path,"bytes":bytes.len(),"beforeSha256":before,"afterSha256":sha(&bytes)}));
    }
    manifest["assets"] = json!(baseline_assets);
    manifest["marketMapAlignment"] = json!({"mapId":1036,"dimensions":[dmap.width,dmap.height],"previousDimensions":[old.width,old.height],"clientDMapSha256":sha(&dmap_bytes),"frozenCorpusManifestSha256":sha(&frozen_bytes),"nativeDMapSha256":sha(&old_map)});
    patch_manifest["assets"] = json!(patch_assets);
    patch_manifest["playerRelocations"] = json!(relocations);
    patch_manifest["rows"] = json!(
        patch_manifest["rows"]
            .as_u64()
            .ok_or("Missing patch count")?
            + relocations.len() as u64
    );
    patch_manifest["checks"] = json!(
        patch_manifest["checks"]
            .as_u64()
            .ok_or("Missing check count")?
            + relocations.len() as u64
    );
    for (name, key) in [
        ("patch.sql", "patchSha256"),
        ("preconditions.sql", "preconditionsSha256"),
        ("postconditions.sql", "postconditionsSha256"),
    ] {
        patch_manifest[key] = json!(sha(&fs::read(new_patch.join(name))?));
    }
    manifest["playerPositionRepairPending"] = json!(!relocations.is_empty());
    patch_manifest["marketMapAlignment"] = manifest["marketMapAlignment"].clone();
    fs::write(
        new_base.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    fs::write(
        new_patch.join("manifest.json"),
        serde_json::to_vec_pretty(&patch_manifest)?,
    )?;
    let validated = payload(&new_base)?;
    if validated["cq.sql"] != source["cq.sql"] {
        return Err("Map bundle changed verified SQL/player data".into());
    }
    println!(
        "Bundled {} frozen Market collision dependencies; native format 1004, 360x360 -> 384x384; verified SQL unchanged",
        baseline_assets.len()
    );
    for r in relocations {
        println!(
            "Required position-only repair: character {} ({},{}) -> ({},{}), original-map walkable tile near NPC {}",
            r.id, r.old_x, r.old_y, r.new_x, r.new_y, r.anchor_npc
        );
    }
    Ok(())
}
