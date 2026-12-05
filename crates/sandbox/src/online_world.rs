//! Initial server-backed scene, deliberately independent of the local profile.
use crate::{
    assets::{Assets, Result},
    character::Character,
    map::Map,
    movement::Player,
};
use sandbox_net::packet::World;
use std::path::Path;
use std::{
    collections::{BTreeSet, HashSet},
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc::SyncSender,
    },
};

#[derive(Default)]
pub struct Progress {
    pub stage: AtomicUsize,
    pub total: AtomicUsize,
    pub decoded: AtomicUsize,
    pub uploaded: AtomicUsize,
}
pub type Texture = (String, Option<image::RgbaImage>);
#[derive(Default)]
pub struct Reuse {
    pub character: Option<Character>,
    pub textures: HashSet<String>,
}
pub struct Appearance {
    pub character: Character,
    pub audio: crate::audio::Prepared,
    pub textures: Vec<(String, image::RgbaImage)>,
}
impl Appearance {
    pub fn prepare(root: &Path, world: &World) -> Result<Self> {
        let mut assets = Assets::open(root)?;
        let character = Character::load_online(&mut assets, world)?;
        let paths: BTreeSet<_> = character.textures().map(str::to_owned).collect();
        let mut textures = Vec::new();
        let mut size = 0_usize;
        for path in paths {
            let image = assets.image(&path)?;
            size = size
                .checked_add(image.as_raw().len())
                .ok_or("Appearance texture size overflow")?;
            if size > 64 * 1024 * 1024 {
                return Err("Appearance textures exceed 64 MiB".into());
            }
            textures.push((path, image));
        }
        let audio = crate::audio::Prepared::load(&mut assets, &character)?;
        Ok(Self {
            character,
            audio,
            textures,
        })
    }
}
impl Progress {
    pub fn status(&self) -> (f32, String) {
        let total = self.total.load(Ordering::Relaxed).max(1) as f32;
        match self.stage.load(Ordering::Acquire) {
            0 => (0.45, "Reading the map…".into()),
            1 => (0.55, "Preparing your character…".into()),
            _ => {
                let done = self.uploaded.load(Ordering::Relaxed);
                (
                    0.65 + 0.23 * self.decoded.load(Ordering::Relaxed) as f32 / total
                        + 0.06 * done as f32 / total,
                    format!(
                        "Preparing the world… {done}/{}",
                        self.total.load(Ordering::Relaxed)
                    ),
                )
            }
        }
    }
}

pub struct Loaded {
    pub effects: Vec<crate::world_effects::Instance>,
    pub appearance_reused: bool,
    pub minimap: Option<crate::minimap::Minimap>,
    pub audio: Option<crate::audio::Prepared>,
    pub stream_assets: Option<Assets>,
    pub map: Map,
    pub character: Character,
    pub player: Player,
}
impl Loaded {
    fn load_progress(
        root: &Path,
        world: &World,
        progress: &Progress,
        reuse: &mut Reuse,
    ) -> Result<Self> {
        let started = std::time::Instant::now();
        let mut assets = Assets::open(root)?;
        let map = Map::load(&mut assets, world.location.map)?;
        let effects = crate::world_effects::load(&mut assets, &map.data)?;
        let minimap = match crate::minimap::Minimap::load(&mut assets, map.id) {
            Ok(minimap) => minimap,
            Err(error) => {
                eprintln!("Minimap unavailable: {error}");
                None
            }
        };
        progress.stage.store(1, Ordering::Release);
        let map_elapsed = started.elapsed();
        let appearance_reused = reuse.character.is_some();
        let character = match reuse.character.take() {
            Some(c) => c,
            None => Character::load_online(&mut assets, world)?,
        };
        let audio = if appearance_reused {
            None
        } else {
            match crate::audio::Prepared::load(&mut assets, &character) {
                Ok(audio) => Some(audio),
                Err(error) => {
                    eprintln!("Character audio unavailable: {error}");
                    None
                }
            }
        };
        for path in character.textures() {
            if !reuse.textures.contains(path) {
                assets.image(path)?;
            }
        }
        let mut player = Player::new(
            &map,
            Some([i32::from(world.location.x), i32::from(world.location.y)]),
            character.step_durations(),
        )?;
        // Native eight-way ordering shared with walk/jump pose calculations.
        player.facing = -(f32::from(world.location.facing) + 1.0) * std::f32::consts::FRAC_PI_4;
        eprintln!(
            "World {} CPU: map/minimap {:.3}s, character/audio {:.3}s (reused={appearance_reused})",
            world.location.map,
            map_elapsed.as_secs_f64(),
            started.elapsed().saturating_sub(map_elapsed).as_secs_f64()
        );
        Ok(Self {
            effects,
            appearance_reused,
            minimap,
            audio,
            stream_assets: Some(assets),
            map,
            character,
            player,
        })
    }
    pub fn prepare(
        root: &Path,
        world: &World,
        progress: &Progress,
        textures: SyncSender<Texture>,
        viewport: [f32; 2],
    ) -> Result<Self> {
        Self::prepare_with_reuse(root, world, progress, textures, viewport, Reuse::default())
    }
    pub fn prepare_with_reuse(
        root: &Path,
        world: &World,
        progress: &Progress,
        textures: SyncSender<Texture>,
        viewport: [f32; 2],
        mut reuse: Reuse,
    ) -> Result<Self> {
        let mut loaded = Self::load_progress(root, world, progress, &mut reuse)?;
        let ground = loaded.map.project(loaded.player.position);
        let camera = [ground[0] - viewport[0] * 0.5, ground[1] - viewport[1] * 0.5];
        let mut paths: BTreeSet<String> = loaded
            .map
            .sprites
            .iter()
            .filter(|sprite| {
                let p = [sprite.origin[0] - camera[0], sprite.origin[1] - camera[1]];
                let margin = if sprite.depth == f32::NEG_INFINITY {
                    256.0
                } else {
                    4096.0
                };
                p[0] <= viewport[0] && p[1] <= viewport[1] && p[0] >= -margin && p[1] >= -margin
            })
            .flat_map(|sprite| sprite.frames.iter().cloned())
            .collect();
        paths.extend(loaded.character.textures().map(str::to_owned));
        for effect in &loaded.effects {
            let p = loaded.map.project(effect.position);
            if (p[0] - camera[0]).abs() < viewport[0] + 1024.
                && (p[1] - camera[1]).abs() < viewport[1] + 1024.
            {
                paths.extend(effect.model.textures().map(str::to_owned));
            }
        }
        paths.insert("data/pic/Shadow/simpleShadow.dds".into());
        paths.retain(|path| !reuse.textures.contains(path));
        if paths.len() > 8192 {
            return Err("Map texture set exceeds preparation capacity".into());
        }
        progress.total.store(paths.len(), Ordering::Relaxed);
        progress.stage.store(2, Ordering::Release);
        let mut assets = loaded
            .stream_assets
            .take()
            .ok_or("Missing prepared asset reader")?;
        for path in paths {
            // Map catalogs also contain unsupported/non-image resources. Keep
            // the renderer's existing skip policy; required character textures
            // have already been validated by load_progress.
            let image = match assets.image(&path) {
                Ok(image) => Some(image),
                Err(error) => {
                    eprintln!("Skipped map texture {path}: {error}");
                    None
                }
            };
            textures
                .send((path, image))
                .map_err(|_| "World preparation cancelled")?;
            progress.decoded.fetch_add(1, Ordering::Relaxed);
        }
        loaded.stream_assets = Some(assets);
        Ok(loaded)
    }
}

/// Reuse an explicit private probe snapshot for a headless content check.
/// This opens no sockets or audio devices and is not a live-session claim.
fn raw(value: &serde_json::Value, max: usize) -> Result<Vec<u8>> {
    let hex = value.as_str().ok_or("Missing raw packet hex")?;
    if hex.len() > max * 2
        || !hex.len().is_multiple_of(2)
        || !hex.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err("Invalid bounded packet hex".into());
    }
    hex.as_bytes()
        .chunks_exact(2)
        .map(|b| Ok(u8::from_str_radix(std::str::from_utf8(b)?, 16)?))
        .collect()
}
pub fn read_snapshot(input: &Path) -> Result<(World, serde_json::Value)> {
    if std::fs::metadata(input)?.len() > 1024 * 1024 {
        return Err("Snapshot exceeds size limit".into());
    }
    let report: serde_json::Value = serde_json::from_slice(&std::fs::read(input)?)?;
    let number = |key: &str| -> Result<u32> {
        Ok(report["world"][key]
            .as_u64()
            .ok_or("Missing world number")?
            .try_into()?)
    };
    let items = report["world"]["items"]
        .as_array()
        .ok_or("Missing item snapshot")?;
    if items.len() > 512 {
        return Err("Too many snapshot items".into());
    }
    let world = World {
        character: sandbox_net::packet::user_info(&raw(&report["character"]["rawHex"], 104)?)?,
        location: sandbox_net::packet::WorldLocation {
            map: number("map")?,
            x: number("x")?.try_into()?,
            y: number("y")?.try_into()?,
            facing: number("facing")?.try_into()?,
        },
        items: items
            .iter()
            .map(|item| sandbox_net::packet::ItemInfo::decode(&raw(&item["rawHex"], 44)?))
            .collect::<Result<Vec<_>>>()?,
    };
    if world.location.facing > 7 {
        return Err("Invalid server facing".into());
    }
    Ok((world, report))
}
pub fn check_snapshot(root: &Path, input: &Path) -> Result<()> {
    let (world, report) = read_snapshot(input)?;
    let progress = Progress::default();
    let (sender, receiver) = std::sync::mpsc::sync_channel(4);
    let started = std::time::Instant::now();
    let mut resident = HashSet::new();
    let mut loaded = std::thread::scope(|scope| -> Result<Loaded> {
        let world_ref = &world;
        let progress_ref = &progress;
        let worker = scope.spawn(move || {
            Loaded::prepare(root, world_ref, progress_ref, sender, [1366.0, 768.0])
                .map_err(|e| e.to_string())
        });
        let mut count = 0;
        let mut bytes = 0_usize;
        for (path, image) in receiver {
            count += 1;
            if let Some(image) = image {
                bytes += image.as_raw().len();
                resident.insert(path);
            }
        }
        let loaded = worker
            .join()
            .map_err(|_| "World preparation worker failed")?
            .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
        println!(
            "Prepared {count} textures ({:.1} MiB decoded) in {:.2}s; bounded four-image queue, no GPU upload",
            bytes as f64 / 1048576.0,
            started.elapsed().as_secs_f64()
        );
        Ok(loaded)
    })?;
    let reuse = Reuse {
        character: Some(loaded.character.clone()),
        textures: resident,
    };
    let (sender, receiver) = std::sync::mpsc::sync_channel(4);
    let reused_started = std::time::Instant::now();
    std::thread::scope(|scope| -> Result<()> {
        let worker = scope.spawn(|| {
            Loaded::prepare_with_reuse(
                root,
                &world,
                &Progress::default(),
                sender,
                [1366., 768.],
                reuse,
            )
            .map_err(|e| e.to_string())
        });
        let mut count = 0;
        for (_, image) in receiver {
            count += usize::from(image.is_some());
        }
        let reused = worker
            .join()
            .map_err(|_| "Reuse worker failed")?
            .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
        if !reused.appearance_reused || reused.audio.is_some() || count != 0 {
            return Err("Resident world replay repeated appearance/audio/texture work".into());
        }
        println!(
            "Resident snapshot replay prepared in {:.3}s, no repeated character/audio/texture decoding; CPU-only, no live transfer",
            reused_started.elapsed().as_secs_f64()
        );
        Ok(())
    })?;
    if let Some(part) = loaded.character.parts.first() {
        if let Some(effect) = &loaded.character.cool_full {
            for part in &effect.parts {
                let uv_min = [0, 1].map(|axis| {
                    part.mesh
                        .vertices
                        .iter()
                        .map(|v| {
                            if axis == 0 {
                                v.texture_coordinate.x
                            } else {
                                v.texture_coordinate.y
                            }
                        })
                        .fold(f32::INFINITY, f32::min)
                });
                let uv_max = [0, 1].map(|axis| {
                    part.mesh
                        .vertices
                        .iter()
                        .map(|v| {
                            if axis == 0 {
                                v.texture_coordinate.x
                            } else {
                                v.texture_coordinate.y
                            }
                        })
                        .fold(f32::NEG_INFINITY, f32::max)
                });
                println!(
                    "Cool atlas {} rows {} UV {:?}..{:?}",
                    part.mesh.name, part.mesh.texture_rows, uv_min, uv_max
                );
            }
        }
        let social = crate::action::Action::Social(sandbox_net::social::Social::Cool);
        if loaded
            .character
            .cool_sample(social, Some(5.), None)
            .is_some()
        {
            return Err("Online Cool effect predicted without native grant".into());
        }
        for full_set in [false, true] {
            let effect = if full_set {
                &loaded.character.cool_full
            } else {
                &loaded.character.cool
            };
            if let Some(effect) = effect {
                let echo = sandbox_net::movement::CoolEcho {
                    profession: world.character.profession,
                    full_set,
                    started: std::time::Instant::now()
                        - std::time::Duration::from_secs_f32(effect.delay + effect.duration * 0.5),
                };
                let (selected, _) = loaded
                    .character
                    .cool_sample(social, Some(5.), Some(echo))
                    .ok_or("Native Cool variant unavailable")?;
                if selected.name != effect.name {
                    return Err("Wrong native Cool variant".into());
                }
                let expired = sandbox_net::movement::CoolEcho {
                    started: std::time::Instant::now()
                        - std::time::Duration::from_secs_f32(effect.delay + effect.duration + 1.),
                    ..echo
                };
                if loaded
                    .character
                    .cool_sample(social, Some(5.), Some(expired))
                    .is_some()
                    || loaded
                        .character
                        .cool_sample(crate::action::Action::Idle, Some(5.), Some(echo))
                        .is_some()
                {
                    return Err("Native Cool burst repeats/leaks".into());
                }
            }
        }
        println!(
            "Packed Cool grants select both native variants; absent/expired/cancelled grants stay silent"
        );
        let path = part.texture.clone();
        let mut stream = crate::texture_stream::Stream::start(
            loaded
                .stream_assets
                .take()
                .ok_or("Missing scene stream reader")?,
        )?;
        stream.request(&path);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            if let Some((returned, image)) = stream.poll() {
                if returned != path || image.is_none() {
                    return Err("Background texture decode failed".into());
                }
                println!("Scene texture decoder reused the prepared reader successfully");
                break;
            }
            if std::time::Instant::now() >= deadline {
                return Err("Background texture decoder timed out".into());
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
    let mut npc_count = 0;
    if let Some(npcs) = report["npcs"].as_array() {
        if npcs.len() > 512 {
            return Err("Too many snapshot NPCs".into());
        }
        let mut assets = Assets::open(root)?;
        let mut models = std::collections::HashMap::new();
        for value in npcs {
            let npc = sandbox_net::packet::NpcInfo::decode(&raw(&value["rawHex"], 276)?)?;
            if u32::from(npc.x) >= loaded.map.data.width
                || u32::from(npc.y) >= loaded.map.data.height
                || npc.lookface % 10 > 7
            {
                return Err("NPC position/facing outside the map profile".into());
            }
            let appearance = npc.lookface / 10;
            if let std::collections::hash_map::Entry::Vacant(entry) = models.entry(appearance) {
                entry.insert(crate::npc::Model::load(&mut assets, appearance)?);
            }
            let model = &models[&appearance];
            for part in &model.parts {
                for time in [0.0, 0.17, 0.53, 1.1] {
                    if model
                        .vertices(part, time, npc.lookface % 10)
                        .iter()
                        .any(|(p, uv)| p.iter().chain(uv).any(|n| !n.is_finite()))
                    {
                        return Err("Nonfinite NPC skinning".into());
                    }
                }
            }
            println!(
                "NPC assets OK: {} id {} at ({},{}) appearance {}, {} mesh parts",
                model.name,
                npc.identity,
                npc.x,
                npc.y,
                appearance,
                model.parts.len()
            );
            npc_count += 1;
        }
    }
    if loaded.character.name != world.character.name
        || !loaded.character.guild.is_empty()
        || !loaded.character.guild_rank.is_empty()
        || loaded.character.maximum_health != 0
    {
        return Err("Offline profile leaked into online character".into());
    }
    for slot in [4, 5] {
        let expected = world.items.iter().find(|i| i.slot == slot).map(|i| i.kind);
        let actual = loaded
            .character
            .weapons
            .iter()
            .find(|w| {
                matches!(
                    (slot, w.slot),
                    (4, sandbox_data::weapon_action::WeaponSlot::Main)
                        | (5, sandbox_data::weapon_action::WeaponSlot::Off)
                )
            })
            .map(|w| w.item);
        if expected != actual {
            return Err("Server equipment mismatch".into());
        }
    }
    for weapon in &loaded.character.weapons {
        use sandbox_data::weapon_action::WeaponSlot;
        let socket = match (weapon.slot, weapon.item / 1000) {
            (WeaponSlot::Main, 500) => "v_l_weapon",
            (WeaponSlot::Main, _) | (WeaponSlot::Off, 1050) => "v_r_weapon",
            (WeaponSlot::Off, _) => "v_l_weapon",
        };
        if weapon.socket != socket {
            return Err("Online weapon uses the wrong visual hand".into());
        }
    }
    println!(
        "Recorded server snapshot assets OK: {} body {}, map {} at {:?}, {} items, {} equipped weapons, {npc_count} NPCs; no sockets/audio/GUI opened",
        loaded.character.name,
        loaded.character.body_id,
        loaded.map.id,
        loaded.player.cell(),
        world.items.len(),
        loaded.character.weapons.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn network_completion_is_not_world_readiness_and_preparation_counts_real_work() {
        let p = Progress::default();
        assert_eq!(p.status().0, 0.45);
        p.stage.store(1, Ordering::Relaxed);
        assert_eq!(p.status().0, 0.55);
        p.total.store(100, Ordering::Relaxed);
        p.stage.store(2, Ordering::Relaxed);
        let empty = p.status().0;
        p.decoded.store(50, Ordering::Relaxed);
        let decoded = p.status().0;
        p.uploaded.store(50, Ordering::Relaxed);
        let uploaded = p.status().0;
        assert!(empty < decoded && decoded < uploaded && uploaded < 1.0);
        p.decoded.store(100, Ordering::Relaxed);
        p.uploaded.store(100, Ordering::Relaxed);
        assert!((p.status().0 - 0.94).abs() < 0.0001);
    }
}
