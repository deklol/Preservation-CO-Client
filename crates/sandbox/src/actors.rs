//! Server actors with worker-prepared appearances and presentation-only motion.
use crate::{action::Action, assets::Assets, character::Character};
use sandbox_net::actors::{Actor, Motion};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::Path,
    time::Instant,
};

fn key(actor: &Actor) -> String {
    let s = &actor.spawn;
    format!(
        "{}:{:?}:{:?}:{}:{}",
        s.lookface,
        s.equipment,
        s.colors,
        s.hair,
        if !s.human() { s.name() } else { "" }
    )
}
type Prepared = Vec<(String, Result<(Character, crate::audio::Prepared), String>)>;
type PreparedEffects = (
    Vec<(String, Result<crate::character::CoolEffect, String>)>,
    Vec<(String, Result<rodio::buffer::SamplesBuffer, String>)>,
    Vec<(
        String,
        Result<sandbox_data::terrain_magic::Sequence, String>,
    )>,
);
pub struct Visual {
    pub actor: u32,
    pub started: Instant,
    pub name: String,
    pub delay: f32,
    pub looping: bool,
    pub fixed_position: Option<[f32; 2]>,
    pub offset: [f32; 2],
    pub rotation: f32,
}
impl Visual {
    fn role(actor: u32, started: Instant, name: String, delay: f32, looping: bool) -> Self {
        Self {
            actor,
            started,
            name,
            delay,
            looping,
            fixed_position: None,
            offset: [0.; 2],
            rotation: 0.,
        }
    }
}
#[derive(Default)]
pub struct Scene {
    terrain: HashMap<String, sandbox_data::terrain_magic::Sequence>,
    failed_terrain: HashSet<String>,
    local_identity: u32,
    pub local_flags: u64,
    pub status_catalog: Option<std::sync::Arc<sandbox_data::status_effect::Catalog>>,
    status_clocks: BTreeMap<(u32, u64), (String, Instant)>,
    recent_sounds: HashMap<u32, (Instant, crate::audio::Prepared)>,
    pub learned: Vec<sandbox_net::combat::Skill>,
    pub effect_sounds: HashMap<String, rodio::buffer::SamplesBuffer>,
    failed_sounds: HashSet<String>,
    pub magic: Option<std::sync::Arc<sandbox_data::magic::Catalog>>,
    pub effects: HashMap<String, crate::character::CoolEffect>,
    failed_effects: HashSet<String>,
    effect_job: Option<std::thread::JoinHandle<PreparedEffects>>,
    pub events: Vec<(u64, Instant, sandbox_net::combat::Event)>,
    pub records: BTreeMap<u32, Actor>,
    models: HashMap<String, Character>,
    sounds: HashMap<String, crate::audio::Prepared>,
    failed: HashSet<String>,
    job: Option<std::thread::JoinHandle<Prepared>>,
}
impl Scene {
    pub fn sync_status(&mut self, local_identity: u32, local_flags: u64) {
        self.local_identity = local_identity;
        self.local_flags = local_flags;
        let Some(catalog) = &self.status_catalog else {
            return;
        };
        let mut active = BTreeMap::new();
        for (identity, flags) in std::iter::once((local_identity, local_flags)).chain(
            self.records
                .values()
                .map(|a| (a.spawn.identity, a.spawn.flags)),
        ) {
            if identity == 0 {
                continue;
            }
            for (mask, name) in &catalog.effects {
                if flags & mask != 0 && active.len() < 128 {
                    let value = self
                        .status_clocks
                        .get(&(identity, *mask))
                        .cloned()
                        .unwrap_or_else(|| (name.clone(), Instant::now()));
                    active.insert((identity, *mask), value);
                }
            }
        }
        self.status_clocks = active;
    }
    pub fn reaction(
        &self,
        identity: u32,
        position: [f32; 2],
        model: &Character,
        now: Instant,
    ) -> Option<(Action, f32)> {
        for (_, received, event) in self.events.iter().rev() {
            let (action, delay) = match event {
                sandbox_net::combat::Event::PickupStarted {
                    actor,
                    position: tile,
                } if *actor == identity
                    && identity == self.local_identity
                    && [0, 1]
                        .iter()
                        .all(|i| (position[*i] - f32::from(tile[*i])).abs() < 0.1) =>
                {
                    (Action::Pickup, 0.)
                }
                sandbox_net::combat::Event::Interaction(p)
                    if p.target == identity && [2, 25].contains(&p.kind) =>
                {
                    (
                        if p.value > 0 {
                            Action::Hit
                        } else {
                            Action::Hurt
                        },
                        0.,
                    )
                }
                sandbox_net::combat::Event::Spell(p)
                    if p.targets.iter().any(|t| t.0 == identity && t.1 > 0) =>
                {
                    let Some(d) = self
                        .magic
                        .as_ref()
                        .and_then(|c| c.records.get(&(u32::from(p.skill), u32::from(p.level))))
                    else {
                        continue;
                    };
                    if ![1, 3, 4, 5].contains(&d.sort()) {
                        continue;
                    }
                    (
                        Action::Hit,
                        (d.number(1116).min(60_000) + d.number(1580).min(60_000)) as f32 / 1000.,
                    )
                }
                sandbox_net::combat::Event::Spell(p) if p.actor == identity => {
                    let Some(d) = self
                        .magic
                        .as_ref()
                        .and_then(|c| c.records.get(&(u32::from(p.skill), u32::from(p.level))))
                    else {
                        continue;
                    };
                    let action = match d.number(144) {
                        401 => Action::Attack,
                        403 => Action::Spin,
                        903 => Action::Magic,
                        _ => continue,
                    };
                    (action, 0.)
                }
                _ => continue,
            };
            let elapsed = now.saturating_duration_since(*received).as_secs_f32() - delay;
            if elapsed < 0. {
                continue;
            }
            let flags = if identity == self.local_identity {
                self.local_flags
            } else {
                self.records.get(&identity).map_or(0, |a| a.spawn.flags)
            };
            let base = model.duration(action);
            let duration = (if action == Action::Hit {
                sandbox_net::combat::locomotion_duration(base, flags)
            } else if matches!(action, Action::Attack | Action::Spin) {
                sandbox_net::combat::attack_duration(base, flags)
            } else {
                base
            })
            .as_secs_f32()
            .max(0.001);
            return (elapsed < duration).then_some((action, elapsed / duration));
        }
        None
    }
    pub fn pose(&self, actor: &Actor, model: &Character, now: Instant) -> Pose {
        let mut result = pose(actor, model, now);
        if actor.motion != Motion::Dead
            && let Some((action, progress)) =
                self.reaction(actor.spawn.identity, result.position, model, now)
        {
            result.action = action;
            result.progress = Some(progress);
        }
        result
    }
    pub fn sound_cues(&self, skill: u16, level: u16) -> Vec<(String, f32)> {
        let Some(d) = self
            .magic
            .as_ref()
            .and_then(|c| c.records.get(&(u32::from(skill), u32::from(level))))
        else {
            return Vec::new();
        };
        [
            (856, 0.),
            (
                1184,
                (d.number(1116).min(60000) + d.number(1580).min(60000)) as f32 / 1000.,
            ),
        ]
        .into_iter()
        .filter_map(|(offset, delay)| d.asset(offset).map(|s| (s, delay)))
        .collect()
    }
    pub fn visuals(&self) -> Vec<Visual> {
        let mut result = Vec::new();
        for ((actor, _), (name, started)) in self
            .status_clocks
            .iter()
            .filter(|((id, _), _)| *id == self.local_identity)
            .chain(
                self.status_clocks
                    .iter()
                    .filter(|((id, _), _)| *id != self.local_identity),
            )
            .take(64)
        {
            result.push(Visual::role(*actor, *started, name.clone(), 0., true));
        }
        for (_, time, event) in self.events.iter().rev() {
            if time.elapsed().as_secs() > 60 {
                continue;
            }
            match event {
                sandbox_net::combat::Event::RoleEffect(p) => result.extend(
                    p.names
                        .iter()
                        .take(4)
                        .map(|name| Visual::role(p.actor, *time, name.clone(), 0., false)),
                ),
                sandbox_net::combat::Event::Spell(p) => {
                    if let Some(d) = self
                        .magic
                        .as_ref()
                        .and_then(|c| c.records.get(&(u32::from(p.skill), u32::from(p.level))))
                    {
                        if let Some(name) = d.asset(792) {
                            result.push(Visual::role(p.actor, *time, name, 0., false));
                        }
                        if let Some(name) = d.asset(1120) {
                            let delay = d.number(1116).min(60000) as f32 / 1000.;
                            result.extend(
                                p.targets
                                    .iter()
                                    .take(16)
                                    .map(|t| Visual::role(t.0, *time, name.clone(), delay, false)),
                            );
                        }
                        result.extend(self.terrain_visuals(p, *time, d));
                    }
                }
                _ => {}
            }
            if result.len() >= 128 {
                result.truncate(128);
                break;
            }
        }
        result
    }
    fn terrain_visuals(
        &self,
        p: &sandbox_net::combat::SpellEffect,
        started: Instant,
        d: &sandbox_data::magic::Definition,
    ) -> Vec<Visual> {
        if d.playback() != 3 {
            return Vec::new();
        }
        let Some(sequence) = d.asset(1444).and_then(|name| self.terrain.get(&name)) else {
            return Vec::new();
        };
        let Some(source) = p.source_position else {
            return Vec::new();
        };
        let directional = [3, 4, 14].contains(&d.sort());
        let origin = if directional { source } else { p.position };
        let dx = f32::from(p.position[0]) - f32::from(source[0]);
        let dy = f32::from(p.position[1]) - f32::from(source[1]);
        let facing =
            crate::motion_math::direction_towards(source.map(f32::from), p.position.map(f32::from));
        sequence
            .entries
            .iter()
            .enumerate()
            .take(64)
            .map(|(index, row)| {
                // Stable per-cast presentation jitter; the original resamples at tick.
                let jitter = if row.parameter > 0 {
                    u32::from(p.skill)
                        .wrapping_mul(1664525)
                        .wrapping_add(index as u32 * 1013)
                        % row.parameter as u32
                } else {
                    0
                };
                Visual {
                    actor: p.actor,
                    started,
                    name: row.effect.clone(),
                    delay: (row.delay_ms + jitter) as f32 / 1000.,
                    looping: false,
                    fixed_position: Some(origin.map(f32::from)),
                    offset: if directional {
                        row.directed_offset([(dx - dy) * 32., (dx + dy) * 16.])
                    } else {
                        row.offset
                    },
                    rotation: if directional {
                        (-3. - f32::from(facing)) * 45. * 0.017444445
                    } else {
                        0.
                    },
                }
            })
            .collect()
    }
    pub fn replace(&mut self, actors: Vec<Actor>) {
        let identities: HashSet<_> = actors.iter().map(|a| a.spawn.identity).collect();
        for (id, actor) in &self.records {
            if !identities.contains(id)
                && let Some(sound) = self.sounds.get(&key(actor))
            {
                self.recent_sounds
                    .insert(*id, (Instant::now(), sound.clone()));
            }
        }
        self.recent_sounds
            .retain(|id, (time, _)| !identities.contains(id) && time.elapsed().as_secs() < 3);
        while self.recent_sounds.len() > 64 {
            if let Some(id) = self
                .recent_sounds
                .iter()
                .min_by_key(|(_, v)| v.0)
                .map(|(id, _)| *id)
            {
                self.recent_sounds.remove(&id);
            }
        }
        self.records = actors.into_iter().map(|a| (a.spawn.identity, a)).collect();
    }
    pub fn model(&self, actor: &Actor) -> Option<&Character> {
        self.models.get(&key(actor))
    }
    pub fn sound(&self, identity: u32) -> Option<&crate::audio::Prepared> {
        self.records
            .get(&identity)
            .and_then(|a| self.sounds.get(&key(a)))
            .or_else(|| {
                self.recent_sounds
                    .get(&identity)
                    .filter(|(time, _)| time.elapsed().as_secs() < 3)
                    .map(|(_, sound)| sound)
            })
    }
    pub fn poll(&mut self, root: &Path) {
        self.poll_effects(root);
        if self.job.as_ref().is_some_and(|j| j.is_finished()) {
            match self.job.take().expect("finished actor job").join() {
                Ok(models) => {
                    for (k, result) in models {
                        match result {
                            Ok((model, sound)) => {
                                self.sounds.insert(k.clone(), sound);
                                self.models.insert(k, model);
                            }
                            Err(error) => {
                                eprintln!("Actor appearance unavailable ({k}): {error}");
                                self.failed.insert(k);
                            }
                        }
                    }
                }
                Err(_) => {
                    self.failed.extend(self.records.values().map(key));
                }
            }
        }
        if self.job.is_some() {
            return;
        }
        let visible: HashSet<_> = self.records.values().map(key).collect();
        self.models.retain(|k, _| visible.contains(k));
        self.sounds.retain(|k, _| visible.contains(k));
        self.failed.retain(|k| visible.contains(k));
        let capacity = 64_usize.saturating_sub(self.models.len() + self.failed.len());
        let mut seen = HashSet::new();
        let missing: Vec<_> = self
            .records
            .values()
            .filter_map(|a| {
                let k = key(a);
                (!self.models.contains_key(&k)
                    && !self.failed.contains(&k)
                    && seen.insert(k.clone()))
                .then(|| (k, a.spawn.clone()))
            })
            .take(capacity.min(4))
            .collect();
        if missing.is_empty() {
            return;
        }
        let root = root.to_owned();
        self.job = Some(std::thread::spawn(move || {
            let mut assets = match Assets::open(&root) {
                Ok(a) => a,
                Err(e) => {
                    return missing
                        .into_iter()
                        .map(|(k, _)| (k, Err(e.to_string())))
                        .collect();
                }
            };
            missing
                .into_iter()
                .map(|(k, s)| {
                    (
                        k,
                        Character::load_actor(&mut assets, &s)
                            .and_then(|model| {
                                let sound = crate::audio::Prepared::load(&mut assets, &model)?;
                                Ok((model, sound))
                            })
                            .map_err(|e| e.to_string()),
                    )
                })
                .collect()
        }));
    }
    fn poll_effects(&mut self, root: &Path) {
        if self.effect_job.as_ref().is_some_and(|j| j.is_finished()) {
            match self.effect_job.take().expect("finished effect job").join() {
                Ok((results, sounds, terrain)) => {
                    for (name, result) in terrain {
                        match result {
                            Ok(sequence) => {
                                self.terrain.insert(name, sequence);
                            }
                            Err(error) => {
                                eprintln!("Terrain magic {name}: {error}");
                                self.failed_terrain.insert(name);
                            }
                        }
                    }
                    for (name, result) in sounds {
                        match result {
                            Ok(clip) => {
                                self.effect_sounds.insert(name, clip);
                            }
                            Err(error) => {
                                eprintln!("Combat sound {name}: {error}");
                                self.failed_sounds.insert(name);
                            }
                        }
                    }
                    for (name, result) in results {
                        match result {
                            Ok(effect) => {
                                self.effects.insert(name, effect);
                            }
                            Err(error) => {
                                eprintln!("Server effect {name} unavailable: {error}");
                                self.failed_effects.insert(name);
                            }
                        }
                    }
                }
                Err(_) => return,
            }
        }
        if self.effect_job.is_some() {
            return;
        }
        let mut names: HashSet<String> = self
            .visuals()
            .into_iter()
            .map(|v| v.name)
            .take(64)
            .collect();
        let profiles = self.learned.iter().map(|s| (s.identity, s.level)).chain(
            self.events.iter().filter_map(|(_, _, e)| {
                if let sandbox_net::combat::Event::Spell(p) = e {
                    Some((p.skill, p.level))
                } else {
                    None
                }
            }),
        );
        let terrain_names: HashSet<_> = profiles
            .filter_map(|(id, level)| {
                self.magic
                    .as_ref()?
                    .records
                    .get(&(u32::from(id), u32::from(level)))
            })
            .filter(|d| d.playback() == 3)
            .filter_map(|d| d.asset(1444))
            .take(64)
            .collect();
        self.terrain.retain(|name, _| terrain_names.contains(name));
        self.failed_terrain
            .retain(|name| terrain_names.contains(name));
        for sequence in self.terrain.values() {
            for row in &sequence.entries {
                if names.len() < 64 {
                    names.insert(row.effect.clone());
                }
            }
        }
        let missing_terrain: Vec<_> = terrain_names
            .into_iter()
            .filter(|name| !self.terrain.contains_key(name) && !self.failed_terrain.contains(name))
            .take(4)
            .collect();
        for skill in &self.learned {
            if let Some(d) = self.magic.as_ref().and_then(|c| {
                c.records
                    .get(&(u32::from(skill.identity), u32::from(skill.level)))
            }) {
                for offset in [792, 1120] {
                    if names.len() < 64
                        && let Some(name) = d.asset(offset)
                    {
                        names.insert(name);
                    }
                }
            }
        }
        let mut sounds: HashSet<_> = self
            .events
            .iter()
            .filter(|(_, time, _)| time.elapsed().as_secs() < 60)
            .filter_map(|(_, _, e)| {
                if let sandbox_net::combat::Event::Spell(p) = e {
                    Some(self.sound_cues(p.skill, p.level))
                } else {
                    None
                }
            })
            .flatten()
            .map(|(name, _)| name)
            .take(64)
            .collect();
        for skill in &self.learned {
            for (name, _) in self.sound_cues(skill.identity, skill.level) {
                if sounds.len() < 64 {
                    sounds.insert(name);
                }
            }
        }
        self.effect_sounds.retain(|name, _| sounds.contains(name));
        self.failed_sounds.retain(|name| sounds.contains(name));
        let missing_audio: Vec<_> = sounds
            .into_iter()
            .filter(|name| {
                !self.effect_sounds.contains_key(name) && !self.failed_sounds.contains(name)
            })
            .take(4)
            .collect();
        self.effects.retain(|name, _| names.contains(name));
        self.failed_effects.retain(|name| names.contains(name));
        let missing: Vec<_> = names
            .into_iter()
            .filter(|name| !self.effects.contains_key(name) && !self.failed_effects.contains(name))
            .take(4)
            .collect();
        if missing.is_empty() && missing_audio.is_empty() && missing_terrain.is_empty() {
            return;
        }
        let root = root.to_owned();
        self.effect_job = Some(std::thread::spawn(move || {
            let prepare = || -> crate::assets::Result<_> {
                let mut assets = Assets::open(&root)?;
                let catalog = crate::weapon_effects::Catalog::load(&mut assets)?;
                let textures =
                    sandbox_data::ini::IdPathCatalog::parse(&assets.read("ini/3dtexture.ini")?);
                Ok((assets, catalog, textures))
            };
            let (mut assets, catalog, textures) = match prepare() {
                Ok(v) => v,
                Err(e) => {
                    return (
                        missing
                            .into_iter()
                            .map(|name| (name, Err(e.to_string())))
                            .collect(),
                        missing_audio
                            .into_iter()
                            .map(|name| (name, Err(e.to_string())))
                            .collect(),
                        missing_terrain
                            .into_iter()
                            .map(|name| (name, Err(e.to_string())))
                            .collect(),
                    );
                }
            };
            let models = missing
                .into_iter()
                .map(|name| {
                    let result = crate::character::CoolEffect::load(
                        &mut assets,
                        &catalog,
                        &textures,
                        name.clone(),
                    )
                    .map_err(|e| e.to_string());
                    (name, result)
                })
                .collect();
            let sounds = missing_audio
                .into_iter()
                .map(|name| {
                    let result = assets
                        .read(&name)
                        .and_then(crate::audio::decode_audio_bytes)
                        .map_err(|e| e.to_string());
                    (name, result)
                })
                .collect();
            let terrain = missing_terrain
                .into_iter()
                .map(|name| {
                    let result = assets
                        .read(&format!("ini/tme/{name}"))
                        .and_then(|b| sandbox_data::terrain_magic::Sequence::parse(&b))
                        .map_err(|e| e.to_string());
                    (name, result)
                })
                .collect();
            (models, sounds, terrain)
        }));
    }
}

/// Explicit headless regression through the same reaction/mesh path as the GPU.
pub fn export_pickup(
    assets: &mut Assets,
    character: &Character,
    output: &Path,
) -> crate::assets::Result<()> {
    let started = Instant::now();
    let position = [444, 453];
    let mut scene = Scene {
        local_identity: 42,
        ..Default::default()
    };
    scene.events.push((
        1,
        started,
        sandbox_net::combat::Event::PickupStarted {
            actor: 42,
            position,
        },
    ));
    let duration = character.duration(Action::Pickup);
    let mut strip = image::RgbaImage::from_pixel(256 * 5, 384, image::Rgba([48, 56, 64, 255]));
    let mut samples = Vec::new();
    for (index, fraction) in [0., 0.25, 0.5, 0.75, 1.05].into_iter().enumerate() {
        let now = started + duration.mul_f32(fraction);
        if index == 2 || index == 4 {
            // Incoming self echoes, including one after the clip, never restart it.
            scene.events.push((
                index as u64 + 1,
                now,
                sandbox_net::combat::Event::Pickup {
                    actor: 42,
                    position,
                },
            ));
        }
        let reaction = scene.reaction(42, position.map(f32::from), character, now);
        if (fraction < 1.) != reaction.is_some()
            || reaction.is_some_and(|(a, _)| a != Action::Pickup)
        {
            return Err("Local pickup presentation requires no incoming animation echo and must finish once".into());
        }
        let (action, progress) = reaction.map_or((Action::Idle, Some(0.)), |(a, p)| (a, Some(p)));
        let batches = character
            .parts
            .iter()
            .filter(|part| part.effect.is_none())
            .map(|part| {
                let points = character.vertices(part, 0., action, 0., progress);
                crate::paperdoll::Batch {
                    texture: part.texture.clone(),
                    blend: crate::weapon_effects::Blend::Alpha,
                    vertices: part
                        .mesh
                        .opaque_indices
                        .iter()
                        .chain(&part.mesh.alpha_indices)
                        .map(|i| {
                            let (p, uv) = points[*i as usize];
                            ([128. + p[0], 300. + p[1], p[2]], uv, 1.)
                        })
                        .collect(),
                }
            })
            .collect();
        let image = crate::paperdoll::render_batches(assets, batches, [256, 384])?;
        image::imageops::overlay(&mut strip, &image, index as i64 * 256, 0);
        samples.push(serde_json::json!({"fraction":fraction,"action":action.catalog_id(),"progress":progress}));
    }
    strip.save(output.join("synthetic-local-pickup-sequence.png"))?;
    std::fs::write(
        output.join("pickup-animation.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"synthetic":true,"socketsOpened":false,"incomingEchoRequired":false,"clipMilliseconds":duration.as_millis(),"samples":samples}),
        )?,
    )?;
    Ok(())
}
pub struct Pose {
    pub position: [f32; 2],
    pub height: f32,
    pub facing: f32,
    pub action: Action,
    pub progress: Option<f32>,
}
pub fn pose(actor: &Actor, model: &Character, now: Instant) -> Pose {
    let elapsed = now.saturating_duration_since(actor.changed).as_secs_f32();
    // Native command 27 defaults to a 200ms impact delay, then action
    // 330's finite fall and action 331's grounded corpse phase.
    if actor.motion == Motion::Dead {
        let elapsed = (elapsed - 0.2).max(0.);
        let duration = model.duration(Action::Dead).as_secs_f32().max(0.001);
        let (action, progress) = if elapsed < duration {
            (Action::Dead, elapsed / duration)
        } else {
            let corpse_duration = model.duration(Action::Corpse).as_secs_f32().max(0.001);
            (
                Action::Corpse,
                ((elapsed - duration) / corpse_duration).clamp(0., 1.),
            )
        };
        return Pose {
            position: actor.position.map(f32::from),
            height: 0.,
            facing: -(f32::from(actor.facing) + 1.) * std::f32::consts::FRAC_PI_4,
            action,
            progress: Some(progress),
        };
    }
    let (action, moving) = match actor.motion {
        Motion::Walk(false) => (
            if actor.sequence.is_multiple_of(2) {
                Action::WalkLeft
            } else {
                Action::WalkRight
            },
            true,
        ),
        Motion::Walk(true) => (
            if actor.sequence.is_multiple_of(2) {
                Action::RunLeft
            } else {
                Action::RunRight
            },
            true,
        ),
        Motion::Jump => (Action::Jump, true),
        Motion::Attack(_) => (Action::Attack, false),
        Motion::Pickup => (Action::Pickup, false),
        Motion::Dead => (Action::Dead, false),
        Motion::Social(id) => (
            sandbox_net::social::Social::from_id(id & 0xffff).map_or(Action::Idle, Action::Social),
            false,
        ),
        _ => (Action::Idle, false),
    };
    let jump = crate::motion_math::jump_motion(
        actor.from.map(f32::from),
        actor.position.map(f32::from),
        model.duration(action),
    );
    let base = if actor.motion == Motion::Jump {
        jump.duration
    } else {
        model.duration(action)
    };
    let duration = match actor.motion {
        Motion::Walk(_) | Motion::Jump => {
            sandbox_net::combat::locomotion_duration(base, actor.spawn.flags)
        }
        Motion::Attack(_) => sandbox_net::combat::attack_duration(base, actor.spawn.flags),
        _ => base,
    }
    .as_secs_f32()
    .max(0.001);
    let progress = (elapsed / duration).clamp(0., 1.);
    let position = [0, 1].map(|i| {
        if moving {
            f32::from(actor.from[i])
                + (f32::from(actor.position[i]) - f32::from(actor.from[i])) * progress
        } else {
            f32::from(actor.position[i])
        }
    });
    Pose {
        position,
        height: if actor.motion == Motion::Jump {
            crate::motion_math::jump_screen_height(jump.peak_screen_pixels, progress)
        } else {
            0.
        },
        facing: -(f32::from(actor.facing) + 1.) * std::f32::consts::FRAC_PI_4,
        action: if (moving || matches!(actor.motion, Motion::Attack(_) | Motion::Pickup))
            && progress >= 1.
        {
            Action::Idle
        } else {
            action
        },
        progress: if actor.motion == Motion::Dead {
            Some(progress)
        } else if matches!(actor.motion, Motion::Attack(_) | Motion::Pickup) {
            Some(progress.min(1.))
        } else if moving {
            (progress < 1.).then_some(progress)
        } else {
            action.presentation(elapsed, duration).1
        },
    }
}
pub fn check_assets(assets: &mut Assets, probe: &Path, output: &Path) -> crate::assets::Result<()> {
    if std::fs::metadata(probe)?.len() > 16 * 1024 * 1024 {
        return Err("Actor probe exceeds limit".into());
    }
    let input: serde_json::Value = serde_json::from_slice(&std::fs::read(probe)?)?;
    let records = input["actors"]
        .as_array()
        .filter(|v| v.len() <= 512)
        .ok_or("Missing bounded native actor records")?;
    std::fs::create_dir(output)?;
    let mut checked = HashSet::new();
    let mut results = Vec::new();
    let mut failed = false;
    for record in records {
        let hex = record["rawHex"]
            .as_str()
            .ok_or("Missing actor packet bytes")?;
        if hex.len() > 2048 || !hex.len().is_multiple_of(2) {
            return Err("Invalid actor hex length".into());
        }
        let bytes = hex
            .as_bytes()
            .chunks_exact(2)
            .map(|c| {
                let text = std::str::from_utf8(c)?;
                Ok(u8::from_str_radix(text, 16)?)
            })
            .collect::<crate::assets::Result<Vec<_>>>()?;
        let spawn = sandbox_net::actors::Spawn::decode(&bytes)?;
        let actor = Actor::new(spawn, Instant::now());
        if !checked.insert(key(&actor)) {
            continue;
        }
        let result = (|| -> crate::assets::Result<_> {
            let model = Character::load_actor(assets, &actor.spawn)?;
            let sound = crate::audio::Prepared::load(assets, &model)?.report();
            let mut textures = 0;
            for path in model.textures() {
                assets.image(path)?;
                textures += 1;
            }
            for action in Action::ALL {
                for part in &model.parts {
                    for p in [0., 0.5, 1.] {
                        let vertices = model.vertices(part, 0., action, 0., Some(p));
                        if vertices.is_empty()
                            || vertices
                                .iter()
                                .any(|(p, uv)| p.iter().chain(uv).any(|v| !v.is_finite()))
                        {
                            return Err("Invalid actor pose".into());
                        }
                    }
                }
            }
            let directory = output.join(format!("actor-{}", actor.spawn.identity));
            std::fs::create_dir(&directory)?;
            crate::paperdoll::export(assets, &model, &directory)?;
            Ok(
                serde_json::json!({"name":actor.spawn.name(),"identity":actor.spawn.identity,"lookface":actor.spawn.lookface,"body":model.body_id,"scale":model.display_scale,"textures":textures,"actions":Action::ALL.len(),"audio":sound,"groundZRange":model.parts.first().map(|part|{
                    let points=model.vertices(part,0.,Action::Idle,0.,Some(0.));
                    points.iter().map(|(p,_)|(p[1]+p[2])*std::f32::consts::FRAC_1_SQRT_2/(0.75*model.display_scale)).fold([f32::INFINITY,f32::NEG_INFINITY],|b,z|[b[0].min(z),b[1].max(z)])
                })}),
            )
        })();
        match result {
            Ok(report) => results.push(report),
            Err(error) => {
                failed = true;
                results.push(serde_json::json!({"name":actor.spawn.name(),"identity":actor.spawn.identity,"error":error.to_string()}));
            }
        }
    }
    std::fs::write(
        output.join("actors.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"renderedAppearances":results,"visualParityVerified":false,"socketsOpened":false}),
        )?,
    )?;
    let catalog = crate::weapon_effects::Catalog::load(assets)?;
    let textures = sandbox_data::ini::IdPathCatalog::parse(&assets.read("ini/3dtexture.ini")?);
    let mut effects = Vec::new();
    for name in [
        "goldendragon",
        "dragonhate",
        "reddragon",
        "phoenix",
        "fastflash",
        "rainbow",
        "goldenkylin",
        "purpleray",
        "moon",
        "recovery",
        "Aegis4",
        "zf2-e250",
        "zf2-e001",
        "SuperXp-3",
        "Tornado",
        "SuperSoldier",
        "Thunder",
        "flysword6",
        "ballblast1",
    ] {
        let check = (|| -> crate::assets::Result<_> {
            let effect =
                crate::character::CoolEffect::load(assets, &catalog, &textures, name.into())?;
            for part in &effect.parts {
                assets.image(&part.texture)?;
            }
            for (frame, seconds) in [0., effect.duration * 0.5, (effect.duration - 0.001).max(0.)]
                .into_iter()
                .enumerate()
            {
                let mut batches = crate::world_effects::Model::sample_parts(
                    &effect.parts,
                    &effect.particles,
                    seconds,
                    false,
                );
                if batches
                    .iter()
                    .flat_map(|b| &b.vertices)
                    .any(|(p, uv, opacity)| {
                        p.iter()
                            .chain(uv)
                            .chain(std::iter::once(opacity))
                            .any(|v| !v.is_finite())
                    })
                {
                    return Err("Invalid standalone effect geometry".into());
                }
                for batch in &mut batches {
                    for (p, _, _) in &mut batch.vertices {
                        p[0] += 256.;
                        p[1] += 300.;
                    }
                }
                crate::paperdoll::render_batches(assets, batches, [512, 512])?
                    .save(output.join(format!("effect-{name}-{frame}.png")))?;
            }
            for p in &effect.particles {
                assets.image(&p.texture)?;
            }
            Ok(
                serde_json::json!({"name":name,"meshes":effect.parts.len(),"particles":effect.particles.len(),"seconds":effect.duration}),
            )
        })();
        match check {
            Ok(value) => effects.push(value),
            Err(error) => {
                if ["goldendragon", "zf2-e250", "zf2-e001", "SuperXp-3"].contains(&name) {
                    failed = true;
                }
                effects.push(serde_json::json!({"name":name,"error":error.to_string()}));
            }
        }
    }
    std::fs::write(
        output.join("combat-effects.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"effects":effects,"visualParityVerified":false,"socketsOpened":false}),
        )?,
    )?;
    if failed {
        return Err("Actor asset coverage has failures; inspect actors.json".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persistent_effect_keeps_its_clock_until_received_status_clears() {
        let mut scene = Scene {
            status_catalog: Some(std::sync::Arc::new(
                sandbox_data::status_effect::Catalog::parse(
                    b"00800000 Tornado NULL\n00040000 SuperSoldier NULL\n",
                )
                .unwrap(),
            )),
            ..Default::default()
        };
        scene.sync_status(42, 0x800000);
        let started = scene.visuals()[0].started;
        scene.sync_status(42, 0x800000 | 0x40);
        let visual = &scene.visuals()[0];
        assert_eq!(visual.started, started);
        assert_eq!(visual.name, "Tornado");
        assert!(visual.looping);
        assert!(visual.fixed_position.is_none());
        assert_eq!(visual.rotation, 0.);
        scene.sync_status(42, 0);
        assert!(scene.visuals().is_empty());
        scene.sync_status(43, 0x40000);
        assert_eq!(scene.visuals()[0].actor, 43);
    }
}
