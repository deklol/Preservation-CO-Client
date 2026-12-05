// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use crate::assets::{Assets, Result};
use sandbox_data::{
    ini::SectionCatalog,
    map::{DMap, GameMapCatalog, MapScene, PuzzleLayout, apply_fixed_scene_layers},
};
use std::collections::{HashMap, hash_map::Entry};

pub struct Sprite {
    pub frames: Vec<String>,
    pub origin: [f32; 2],
    pub depth: f32,
    pub interval: u32,
}
pub struct Map {
    pub id: u32,
    pub data: DMap,
    pub sprites: Vec<Sprite>,
    pub extent: [f32; 2],
}
pub fn camera_origin(player: [f32; 2], extent: [f32; 2], viewport: [f32; 2]) -> [f32; 2] {
    // Native map draw 0x481933 clamps its scroll rectangle before projection.
    // The rewrite's coordinates are measured from the puzzle's top-left.
    [0, 1].map(|axis| {
        if extent[axis] >= viewport[axis] {
            (player[axis] - viewport[axis] * 0.5).clamp(0., extent[axis] - viewport[axis])
        } else {
            (extent[axis] - viewport[axis]) * 0.5
        }
    })
}
impl Map {
    pub fn load(assets: &mut Assets, id: u32) -> Result<Self> {
        let catalog = GameMapCatalog::parse(&assets.read("ini/GameMap.dat")?)?;
        let record = catalog.get(id).ok_or("Map is not in GameMap.dat")?;
        let mut data = DMap::parse(&assets.read(record.dmap_path.as_str())?)?;
        let puzzle = PuzzleLayout::parse(&assets.read(data.puzzle_path.as_str())?)?;
        if !puzzle.cell_layers.is_empty() || !data.additional_puzzle_layers.is_empty() {
            return Err(
                "This minimal renderer supports flat PUL maps, not layered PUX maps".into(),
            );
        }
        let tile = record.tile_size as f32;
        if tile <= 0.0 {
            return Err("invalid map tile size".into());
        }
        let extent = [puzzle.columns as f32 * tile, puzzle.rows as f32 * tile];
        let mut sprites = Vec::new();
        let mut animations = HashMap::new();
        let mut scenes = HashMap::new();
        let ani = SectionCatalog::parse(&assets.read(puzzle.ani_path.as_str())?);
        for (i, id) in puzzle.tiles.iter().enumerate() {
            if *id < 0 {
                continue;
            }
            let frames = frames(&ani, &format!("Puzzle{id}"))?;
            sprites.push(Sprite {
                frames,
                origin: [
                    (i as u32 % puzzle.columns) as f32 * tile,
                    (i as u32 / puzzle.columns) as f32 * tile,
                ],
                depth: f32::NEG_INFINITY,
                interval: 100,
            });
        }
        let project = |x: f32, y: f32| {
            [
                (x - y) * 32.0 + extent[0] * 0.5,
                (x + y - (data.height - 1) as f32) * 16.0 + extent[1] * 0.5,
            ]
        };
        for object in &data.terrain_objects {
            if !object.is_renderable() {
                continue;
            }
            let ani = animation(assets, &mut animations, object.ani_path.as_str())?;
            let p = project(object.x as f32, object.y as f32);
            sprites.push(Sprite {
                frames: frames(ani, &object.section)?,
                origin: [p[0] - object.offset_x as f32, p[1] - object.offset_y as f32],
                depth: (object.x + object.y) as f32,
                interval: object.frame_interval_ms.max(1),
            });
        }
        let scene_objects = data.scene_objects.clone();
        for object in scene_objects {
            if scenes.len() >= 4096 && !scenes.contains_key(object.scene_path.as_str()) {
                return Err("Too many distinct map scenes".into());
            }
            let scene = match scenes.entry(object.scene_path.as_str().to_owned()) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => {
                    entry.insert(MapScene::parse(&assets.read(object.scene_path.as_str())?)?)
                }
            };
            for part in &scene.parts {
                let x = object.x + part.scene_offset_x;
                let y = object.y + part.scene_offset_y;
                let p = [
                    (x - y) as f32 * 32.0 + extent[0] * 0.5,
                    (x + y - (data.height - 1) as i32) as f32 * 16.0 + extent[1] * 0.5,
                ];
                let ani = animation(assets, &mut animations, part.ani_path.as_str())?;
                sprites.push(Sprite {
                    frames: frames(ani, &part.section)?,
                    origin: [p[0] + part.offset_x as f32, p[1] + part.offset_y as f32],
                    depth: (x + y) as f32,
                    interval: part.frame_interval_ms.max(1),
                });
            }
            apply_fixed_scene_layers(&mut data, object.x, object.y, scene);
        }

        sprites.sort_by(|a, b| a.depth.total_cmp(&b.depth));
        Ok(Self {
            id,
            data,
            sprites,
            extent,
        })
    }
    pub fn project(&self, p: [f32; 2]) -> [f32; 2] {
        [
            (p[0] - p[1]) * 32.0 + self.extent[0] * 0.5,
            (p[0] + p[1] - (self.data.height - 1) as f32) * 16.0 + self.extent[1] * 0.5,
        ]
    }
    pub fn unproject(&self, p: [f32; 2]) -> [f32; 2] {
        let d = (p[0] - self.extent[0] * 0.5) / 32.0;
        let s = (p[1] - self.extent[1] * 0.5) / 16.0 + (self.data.height - 1) as f32;
        [(s + d) * 0.5, (s - d) * 0.5]
    }
    pub fn walkable(&self, p: [i32; 2]) -> bool {
        p[0] >= 0
            && p[1] >= 0
            && self
                .data
                .cell(p[0] as u32, p[1] as u32)
                .is_some_and(|c| c.access == 0)
    }
}
// A map can reference the same large ANI thousands of times. Parse each
// catalog/scene once per load instead of repeating file IO and INI parsing.
// This cache is discarded with preparation; frozen/reference assets are unchanged.
fn animation<'a>(
    assets: &mut Assets,
    cache: &'a mut HashMap<String, SectionCatalog>,
    path: &str,
) -> Result<&'a SectionCatalog> {
    if cache.len() >= 256 && !cache.contains_key(path) {
        return Err("Too many distinct map animation catalogs".into());
    }
    Ok(match cache.entry(path.to_owned()) {
        Entry::Occupied(entry) => entry.into_mut(),
        Entry::Vacant(entry) => entry.insert(SectionCatalog::parse(&assets.read(path)?)),
    })
}
fn frames(ani: &SectionCatalog, name: &str) -> Result<Vec<String>> {
    let section = ani
        .section(name)
        .ok_or_else(|| format!("Missing ANI section {name}"))?;
    let count = section
        .first("FrameAmount")
        .unwrap_or("1")
        .parse::<usize>()?;
    if count == 0 || count > 4096 {
        return Err("invalid ANI frame count".into());
    }
    (0..count)
        .map(|i| {
            section
                .first(&format!("Frame{i}"))
                .map(|s| s.replace('\\', "/"))
                .ok_or_else(|| format!("Missing {name}/Frame{i}").into())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn camera_stops_at_each_puzzle_edge_and_centers_small_maps() {
        use super::camera_origin;
        let size = [4096., 2048.];
        let view = [1366., 768.];
        assert_eq!(camera_origin([0., 0.], size, view), [0., 0.]);
        assert_eq!(camera_origin(size, size, view), [2730., 1280.]);
        assert_eq!(camera_origin([2000., 1000.], size, view), [1317., 616.]);
        assert_eq!(
            camera_origin([20., 100.], [512., 512.], [1024., 768.]),
            [-256., -128.]
        );
    }
}
