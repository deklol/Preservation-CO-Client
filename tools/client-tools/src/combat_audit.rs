//! Read-only inventory of original item art and combat effect resources.
use crate::{Result, assets::Assets};
use sandbox_data::{c3::C3Document, ini::SectionCatalog};
use std::{collections::BTreeMap, path::PathBuf};

pub fn run(args: &[std::ffi::OsString]) -> Result<()> {
    if args.len() != 2 {
        return Err("audit-combat-assets <assets> <new-report.json>".into());
    }
    let mut assets = Assets::open(&PathBuf::from(&args[0]))?;
    let output = PathBuf::from(&args[1]);
    let repo = assets
        .root()
        .parent()
        .and_then(|p| p.parent())
        .ok_or("Expected repository-local assets")?;
    if !output
        .parent()
        .ok_or("Missing report directory")?
        .canonicalize()?
        .starts_with(repo.join("private-validation").canonicalize()?)
    {
        return Err("Choose a new report under private-validation".into());
    }
    let mut bytes = assets.read("ini/itemtype.dat")?;
    sandbox_data::dat::decrypt(&mut bytes, 0);
    let text = encoding_rs::WINDOWS_1252.decode(&bytes).0;
    let min = SectionCatalog::parse(&assets.read("ani/ItemMinIcon.Ani")?);
    let floor = SectionCatalog::parse(&assets.read("ani/MapItemIcon.Ani")?);
    let mut paths = BTreeMap::new();
    for id in [2100096, 2100097] {
        for folder in ["ItemMinIcon", "MapItemIcon"] {
            let path = format!("data/{folder}/{id}.dds");
            paths.insert(
                path.clone(),
                assets
                    .image(&path)
                    .map(|_| "ok".to_owned())
                    .unwrap_or_else(|e| e.to_string()),
            );
        }
    }
    let mut items = Vec::new();
    for catalog in [&min, &floor] {
        for section in catalog.sections() {
            let count = section
                .first("FrameAmount")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1)
                .min(32);
            for i in 0..count {
                if let Some(path) = section.first(&format!("Frame{i}"))
                    && !paths.contains_key(path)
                {
                    paths.insert(
                        path.to_owned(),
                        assets
                            .image(path)
                            .map(|_| "ok".to_owned())
                            .unwrap_or_else(|e| e.to_string()),
                    );
                }
            }
        }
    }
    for line in text.lines() {
        let mut fields = line.split_whitespace();
        let Some(id) = fields.next().and_then(|s| s.parse::<u32>().ok()) else {
            continue;
        };
        let name = fields.next().unwrap_or("");
        let art = [
            min.section(&format!("Item{id}"))
                .and_then(|s| s.first("Frame0")),
            floor
                .section(&id.to_string())
                .and_then(|s| s.first("Frame0")),
        ];
        for path in art.into_iter().flatten() {
            if !paths.contains_key(path) {
                paths.insert(
                    path.to_owned(),
                    assets
                        .image(path)
                        .map(|_| "ok".to_owned())
                        .unwrap_or_else(|e| e.to_string()),
                );
            }
        }
        items.push(serde_json::json!({"id":id,"name":name,"inventory":art[0],"floor":art[1]}));
    }
    let magic = sandbox_data::magic::Catalog::parse(&assets.read("ini/MagicType.dat")?)?;
    let skills:Vec<_> = magic.records.values().filter(|d|[1015,1110,1115,1025,5030].contains(&d.identity)).map(|d| {
        let strings:Vec<_>=d.raw.chunks(4).enumerate().filter_map(|(i,_)| { let o=i*4; if o+4>d.raw.len(){return None} let n=d.number(o); (n!=0).then_some((o,n)) }).collect();
        serde_json::json!({"id":d.identity,"level":d.level,"name":d.name,"rawHex":d.raw.iter().map(|b|format!("{b:02x}")).collect::<String>(),"words":strings})
    }).collect();
    let effect_catalog = SectionCatalog::parse(&assets.read("ini/3DEffect.ini")?);
    let mut presentation = Vec::new();
    for d in magic.records.values() {
        let mut dependencies = Vec::new();
        for offset in [468, 792, 1120] {
            if let Some(name) = d.asset(offset) {
                dependencies.push(serde_json::json!({"kind":"roleEffect","offset":offset,"name":name,"mapped":effect_catalog.section(&name).is_some()}));
            }
        }
        for offset in [532, 856, 1184] {
            if let Some(name) = d.asset(offset) {
                let path = if name.to_ascii_lowercase().starts_with("sound/") {
                    name.clone()
                } else {
                    format!("sound/{name}")
                };
                let error = assets.read(&path).err().map(|e| e.to_string());
                dependencies.push(
                    serde_json::json!({"kind":"sound","offset":offset,"name":name,"error":error}),
                );
            }
        }
        let terrain = if d.playback() == 3 {
            d.asset(1444).map(|name| {
                let result = assets.read(&format!("ini/tme/{name}")).and_then(|b| sandbox_data::terrain_magic::Sequence::parse(&b));
                match result {
                    Ok(sequence) => serde_json::json!({"name":name,"entries":sequence.entries.iter().map(|r|serde_json::json!({"effect":r.effect,"mapped":effect_catalog.section(&r.effect).is_some(),"delayMs":r.delay_ms,"jitterMs":r.parameter,"offset":r.offset})).collect::<Vec<_>>()}),
                    Err(e) => serde_json::json!({"name":name,"error":e.to_string()}),
                }
            })
        } else {
            None
        };
        presentation.push(serde_json::json!({"id":d.identity,"level":d.level,"name":d.name,"sort":d.sort(),"playback":d.playback(),"castAction":d.number(144),"dependencies":dependencies,"terrain":terrain,"projectile":(d.playback()==2).then(||d.asset(1444)),"rendererCoverage":match d.playback(){1=>"role",3=>"terrain",2=>"projectile pending",98|99=>"special handler pending",_=>"unclassified"},"intonePresentationVerified":false,"onlineVisualParityVerified":false}));
    }
    let mut effects = Vec::new();
    let mut proficiency_icons = Vec::new();
    for path in [
        "ani/WeaponSkill.Ani",
        "ani/WeaponSkillIcon.Ani",
        "ani/Control.Ani",
        "ani/Magic.Ani",
    ] {
        if let Ok(bytes) = assets.read(path) {
            let ini = SectionCatalog::parse(&bytes);
            proficiency_icons.push(serde_json::json!({"path":path,"sections":ini.sections().iter().filter(|s|s.name.to_lowercase().contains("weapon")||s.name.to_lowercase().contains("profic")).map(|s|s.name.clone()).collect::<Vec<_>>()}));
        }
    }
    let objects = sandbox_data::ini::IdPathCatalog::parse(&assets.read("ini/3DEffectObj.ini")?);
    let mut shape_effects = Vec::new();
    let mut checked = std::collections::BTreeSet::new();
    for (_, path) in objects.iter() {
        if !checked.insert(path.as_str().to_ascii_lowercase()) {
            continue;
        }
        let result = assets
            .read(path.as_str())
            .and_then(|b| Ok(C3Document::parse(&b)?));
        match result {
            Ok(doc) if !doc.shapes.is_empty() => {
                let errors: Vec<_> = doc
                    .shapes
                    .iter()
                    .filter_map(|s| s.ribbon().err().map(|e| e.to_string()))
                    .collect();
                shape_effects.push(serde_json::json!({"path":path.as_str(),"shapes":doc.shapes.len(),"segments":doc.shapes.iter().map(|s|s.segments).collect::<Vec<_>>(),"errors":errors}));
            }
            Err(e) => {
                shape_effects.push(serde_json::json!({"path":path.as_str(),"error":e.to_string()}))
            }
            _ => {}
        }
    }
    for i in 1..=3 {
        let path = format!("c3/effect/dragonhate/{i}.c3");
        let doc = C3Document::parse(&assets.read(&path)?)?;
        effects.push(serde_json::json!({"path":path,"meshes":doc.meshes.iter().map(|m|serde_json::json!({"name":m.name,"vertices":m.vertices.len(),"opaque":m.opaque_indices.len(),"alpha":m.alpha_indices.len(),"bounds":[m.bounds_minimum,m.bounds_maximum]})).collect::<Vec<_>>(),"motions":doc.motions.iter().map(|m|serde_json::json!({"frames":m.frame_count,"bones":m.bone_count})).collect::<Vec<_>>(),"particles":doc.particles.len(),"unknown":doc.unknown_chunks}));
    }
    let motions = sandbox_data::ini::IdPathCatalog::parse(&assets.read("ini/3dmotion.ini")?);
    let mut attacks = Vec::new();
    let timing = assets.read("ini/Action.dat")?;
    for id in [3_628_401, 3_682_401, 999_628_401, 3_999_401, 999_999_401] {
        let path = motions.get(id).cloned();
        let model = path
            .as_ref()
            .and_then(|p| assets.read(p.as_str()).ok())
            .and_then(|b| C3Document::parse(&b).ok());
        let words: Vec<_> = timing[4..]
            .chunks_exact(20)
            .filter(|b| u32::from_le_bytes(b[4..8].try_into().unwrap()) == id)
            .map(|b| {
                b.chunks_exact(4)
                    .map(|n| u32::from_le_bytes(n.try_into().unwrap()))
                    .collect::<Vec<_>>()
            })
            .collect();
        attacks.push(serde_json::json!({"key":id,"path":path.as_ref().map(|p|p.as_str()),"frames":model.map(|d|d.motions.iter().map(|m|m.frame_count).collect::<Vec<_>>()),"timing":words}));
    }
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&args[1])?;
    let mut writer = std::io::BufWriter::new(file);
    serde_json::to_writer_pretty(
        &mut writer,
        &serde_json::json!({"items":items,"paths":paths,"skills":skills,"skillPresentation":presentation,"effects":effects,"shapeEffects":shape_effects,"effectFilesChecked":checked.len(),"attacks":attacks,"proficiencyIcons":proficiency_icons,"socketsOpened":false}),
    )?;
    std::io::Write::flush(&mut writer)?;
    Ok(())
}
