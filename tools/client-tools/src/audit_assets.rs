//! Coverage inventory using the same asset resolver and map loader as the client.
//! This reports loader coverage, not visual or original-client behavioral parity.
use crate::{
    assets::{Assets, Result},
    map,
};
use sandbox_data::map::{DMap, GameMapCatalog, PuzzleLayout};
use std::{collections::HashMap, path::PathBuf};

pub fn run(args: &[std::ffi::OsString]) -> Result<()> {
    let mut args = args.iter();
    let root = PathBuf::from(args.next().ok_or("usage: audit_assets <installation>")?);
    let selected = match (args.next(), args.next(), args.next()) {
        (None, None, None) => None,
        (Some(flag), Some(id), None) if flag == "--map" => {
            Some(id.to_str().ok_or("Invalid map ID")?.parse::<u32>()?)
        }
        _ => return Err("usage: client-tools audit-assets <installation> [--map ID]".into()),
    };
    let mut assets = Assets::open(&root)?;
    let catalog = GameMapCatalog::parse(&assets.read("ini/GameMap.dat")?)?;
    let mut records = catalog.records().collect::<Vec<_>>();
    if let Some(id) = selected {
        records.retain(|record| record.id == id);
        if records.is_empty() {
            return Err("Selected map is not in GameMap.dat".into());
        }
    }
    let total = records.len();
    records.sort_by_key(|record| record.id);
    let mut outcomes = HashMap::new();
    let mut loaded = 0;
    println!("map_id\tdmap\tstatus\tdetail");
    for record in records {
        // Several catalog IDs share one physical map. Inspect each file once.
        let (status, detail) = outcomes
            .entry((record.dmap_path.as_str().to_owned(), record.tile_size))
            .or_insert_with(
                || match inspect(&mut assets, record.id, record.dmap_path.as_str()) {
                    Ok(detail) => ("loaded", detail),
                    Err(error) => ("unsupported_or_missing", error.to_string()),
                },
            );
        if *status == "loaded" {
            loaded += 1;
        }
        println!(
            "{}\t{}\t{}\t{}",
            record.id,
            record.dmap_path.as_str(),
            status,
            detail.replace(['\t', '\r', '\n'], " ")
        );
    }
    eprintln!(
        "{loaded}/{} catalog IDs load; {} distinct DMap/tile-size pairs. Textures/GPU not validated.",
        total,
        outcomes.len()
    );
    Ok(())
}

fn inspect(assets: &mut Assets, id: u32, path: &str) -> Result<String> {
    let data = DMap::parse(&assets.read(path)?)?;
    let puzzle = PuzzleLayout::parse(&assets.read(data.puzzle_path.as_str())?)?;
    if !puzzle.cell_layers.is_empty() || !data.additional_puzzle_layers.is_empty() {
        return Err("layered PUX/additional puzzle layers are rejected by Map::load".into());
    }
    let loaded = map::Map::load(assets, id)?;
    // Exercise the shared projection and walkability methods without a GPU.
    let p = loaded.project([0.0, 0.0]);
    let _ = (loaded.unproject(p), loaded.walkable([0, 0]));
    Ok(format!(
        "{}x{}; sprites={}; portals={}; effects={}; transformed_effects={}; sounds={}; trailing_bytes={}",
        loaded.data.width,
        loaded.data.height,
        loaded.sprites.len(),
        data.portals.len(),
        data.effect_objects.len(),
        data.transformed_effect_objects.len(),
        data.sound_objects.len(),
        data.trailing_bytes.len()
    ))
}
