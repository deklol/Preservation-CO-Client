//! Offline content integrity inventory; never substitutes later-patch resources.
use crate::{Result, assets::Assets};
use sandbox_data::{
    c3::C3Document,
    ini::{IdPathCatalog, SectionCatalog},
};
use std::{collections::BTreeMap, path::PathBuf};

pub fn run(args: &[std::ffi::OsString]) -> Result<()> {
    if args.len() != 2 {
        return Err("audit-content <repository> <new-private-report.json>".into());
    }
    let repo = PathBuf::from(&args[0]).canonicalize()?;
    let output = PathBuf::from(&args[1]);
    if output.exists()
        || !output
            .parent()
            .ok_or("Missing report directory")?
            .canonicalize()?
            .starts_with(repo.join("private-validation").canonicalize()?)
    {
        return Err("Choose a new report inside private-validation".into());
    }
    let mut assets = Assets::open(&repo.join("assets/5065"))?;
    let npcs = SectionCatalog::parse(&assets.read("ini/npc.ini")?);
    let objects = SectionCatalog::parse(&assets.read("ini/3DSimpleObj.ini")?);
    let meshes = IdPathCatalog::parse(&assets.read("ini/3dobj.ini")?);
    let motions = IdPathCatalog::parse(&assets.read("ini/3dmotion.ini")?);
    let textures = IdPathCatalog::parse(&assets.read("ini/3dtexture.ini")?);
    let mut files = BTreeMap::<String, Option<String>>::new();
    let mut profiles = Vec::new();
    for npc in npcs.sections() {
        let result = (|| -> Result<()> {
            for (key, catalog, geometry) in [
                ("StandByMotion", &motions, true),
                ("BlazeMotion", &motions, true),
                ("RestMotion", &motions, true),
            ] {
                let id: u32 = npc.first(key).ok_or("Missing NPC motion ID")?.parse()?;
                check(
                    &mut assets,
                    &mut files,
                    catalog
                        .get(id)
                        .ok_or_else(|| format!("Missing motion catalog ID {id}"))?
                        .as_str(),
                    geometry,
                );
            }
            let id: u32 = npc
                .first("SimpleObjID")
                .ok_or("Missing simple object ID")?
                .parse()?;
            let object = objects
                .section(&format!("ObjIDType{id}"))
                .ok_or("Missing simple object definition")?;
            let count: usize = object
                .first("PartAmount")
                .ok_or("Missing part count")?
                .parse()?;
            if !(1..=16).contains(&count) {
                return Err("NPC part count outside 1..16".into());
            }
            for index in 0..count {
                for (key, catalog, geometry) in [
                    (format!("Part{index}"), &meshes, true),
                    (format!("Texture{index}"), &textures, false),
                ] {
                    let id: u32 = object
                        .first(&key)
                        .ok_or("Missing object part/texture")?
                        .parse()?;
                    check(
                        &mut assets,
                        &mut files,
                        catalog
                            .get(id)
                            .ok_or_else(|| format!("Missing {key} catalog ID {id}"))?
                            .as_str(),
                        geometry,
                    );
                }
            }
            Ok(())
        })();
        profiles.push(serde_json::json!({"profile":npc.name,"definitionError":result.err().map(|e| e.to_string()),"fixedDirection":npc.first("FixDir"),"sourceBlend":npc.first("ASB"),"destinationBlend":npc.first("ADB"),"effect":npc.first("Effect")}));
    }
    let controls = SectionCatalog::parse(&assets.read("ani/Control.Ani")?);
    for section in controls.sections() {
        for property in section
            .properties()
            .iter()
            .filter(|p| p.key.starts_with("Frame") && p.key != "FrameAmount")
        {
            check(&mut assets, &mut files, &property.value, false);
        }
    }
    let failures = files.values().filter(|e| e.is_some()).count();
    let definitions = profiles
        .iter()
        .filter(|p| !p["definitionError"].is_null())
        .count();
    let report = serde_json::json!({"schema":1,"scope":"All npc.ini standby/blaze/rest/object/texture references and Control.Ani bitmaps","laterPatchSubstitution":false,"renderingParityVerified":false,"npcProfiles":profiles,"files":files,"failedFiles":failures,"failedDefinitions":definitions});
    serde_json::to_writer_pretty(
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)?,
        &report,
    )?;
    println!(
        "Content integrity: {} files, {failures} failed files, {definitions} failed NPC definitions; private report written",
        files.len()
    );
    if failures + definitions != 0 {
        return Err(
            "Content inventory found unresolved original references; inspect report".into(),
        );
    }
    Ok(())
}
fn check(
    assets: &mut Assets,
    files: &mut BTreeMap<String, Option<String>>,
    path: &str,
    geometry: bool,
) {
    let key = path.replace('\\', "/").to_ascii_lowercase();
    if files.contains_key(&key) {
        return;
    }
    let result = if geometry {
        assets
            .read(path)
            .and_then(|bytes| C3Document::parse(&bytes).map(|_| ()).map_err(Into::into))
    } else {
        assets.image(path).map(|_| ())
    };
    files.insert(key, result.err().map(|e| e.to_string()));
}

pub fn export_interface(args: &[std::ffi::OsString]) -> Result<()> {
    if !(2..=66).contains(&args.len()) {
        return Err("export-interface <repository> <new-private-directory>".into());
    }
    let repo = PathBuf::from(&args[0]).canonicalize()?;
    let output = PathBuf::from(&args[1]);
    if !output
        .parent()
        .ok_or("Missing output parent")?
        .canonicalize()?
        .starts_with(repo.join("private-validation").canonicalize()?)
    {
        return Err("Use a private-validation directory".into());
    }
    std::fs::create_dir(&output)?;
    let mut assets = Assets::open(&repo.join("assets/5065"))?;
    let catalog = SectionCatalog::parse(&assets.read("ani/Control.Ani")?);
    let mut manifest = Vec::new();
    for name in [
        "Dialog4",
        "Dialog6",
        "Dialog7",
        "Dialog10",
        "Button40",
        "Button43",
        "Button44",
        "Button45",
        "Button46",
        "Button47",
        "Button410",
        "Button411",
        "Button412",
        "Check61",
        "Check62",
        "Check63",
        "Check64",
        "Check65",
        "Check40",
        "Check43",
        "Check46",
        "Progress40",
        "Progress41",
        "Progress42",
        "Slider0",
        "Button71",
        "Button72",
        "Button0",
        "Button7",
        "Check61",
        "Check100",
        "Slider100",
        "Image40",
        "Image41",
    ] {
        let Some(section) = catalog.section(name) else {
            continue;
        };
        for frame in 0..section
            .first("FrameAmount")
            .unwrap_or("0")
            .parse::<usize>()?
            .min(64)
        {
            let path = section
                .first(&format!("Frame{frame}"))
                .ok_or("Missing art frame")?;
            let image = assets.image(path)?;
            image.save(output.join(format!("{name}-{frame}.png")))?;
            manifest.push(serde_json::json!({"section":name,"frame":frame,"source":path,"width":image.width(),"height":image.height()}));
        }
    }
    for (index, path) in args.iter().skip(2).enumerate() {
        let path = path.to_str().ok_or("Invalid bitmap path")?;
        match assets.image(path) {
            Ok(image) => {
                image.save(output.join(format!("bitmap-{index}.png")))?;
                manifest.push(serde_json::json!({"source":path,"file":format!("bitmap-{index}.png"),"width":image.width(),"height":image.height()}));
            }
            Err(error) => {
                manifest.push(serde_json::json!({"source":path,"error":error.to_string()}))
            }
        }
    }
    serde_json::to_writer_pretty(
        std::fs::File::create(output.join("manifest.json"))?,
        &manifest,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn audit_checks_case_insensitive_resources_once_and_reports_malformed_images() -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "content-audit-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
        std::fs::create_dir(&root)?;
        image::RgbaImage::new(1, 1).save(root.join("Tile.png"))?;
        std::fs::write(root.join("bad.png"), b"invalid image")?;
        let mut assets = Assets::open(&root)?;
        let mut files = BTreeMap::new();
        check(&mut assets, &mut files, "tile.png", false);
        check(&mut assets, &mut files, "TILE.PNG", false);
        assert_eq!(files.len(), 1);
        assert!(files["tile.png"].is_none());
        check(&mut assets, &mut files, "bad.png", false);
        assert!(files["bad.png"].is_some());
        std::fs::remove_dir_all(root)?;
        Ok(())
    }
}
