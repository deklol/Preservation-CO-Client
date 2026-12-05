// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use crate::action::Action;
use crate::assets::{Assets, Result};
use sandbox_data::{
    c3::{C3Document, C3Mesh, C3Motion, Matrix4, Vector3},
    ini::{IdPathCatalog, SectionCatalog},
};

#[derive(Clone)]
pub struct Part {
    pub mesh: C3Mesh,
    pub texture: String,
    pub(crate) local: Option<C3Motion>,
    pub(crate) track: usize,
    pub(crate) effect: Option<crate::weapon_effects::Timing>,
}
#[derive(Clone)]
pub struct Character {
    pub display_scale: f32,
    pub cool: Option<CoolEffect>,
    pub cool_full: Option<CoolEffect>,
    server_owned: bool,
    pub parts: Vec<Part>,
    pub particles: Vec<crate::weapon_effects::ParticleEffect>,
    pub weapons: Vec<WeaponBinding>,
    actions: Vec<C3Document>,
    intervals: [f32; Action::ALL.len()],
    pub body_id: u32,
    pub weapon_action: u32,
    pub profession: Option<u16>,
    pub name: String,
    pub guild: String,
    pub guild_rank: String,
    pub health: u32,
    pub maximum_health: u32,
}
#[derive(Clone)]
pub struct CoolEffect {
    pub name: String,
    pub parts: Vec<Part>,
    pub particles: Vec<crate::weapon_effects::ParticleEffect>,
    pub delay: f32,
    pub duration: f32,
}
impl CoolEffect {
    pub fn load(
        assets: &mut Assets,
        effects: &crate::weapon_effects::Catalog,
        textures: &IdPathCatalog,
        name: String,
    ) -> Result<Self> {
        let (parts, particles) = effects.named(assets, &name, usize::MAX, textures)?;
        let duration = parts
            .iter()
            .map(Part::effect_duration)
            .chain(
                particles
                    .iter()
                    .map(|p| p.system.frames.len() as f32 * p.timing.interval_ms / 1000.),
            )
            .fold(0., f32::max);
        Ok(Self {
            delay: effects.delay(&name)?,
            name,
            parts,
            particles,
            duration,
        })
    }
    pub fn sample(&self, action: Action, elapsed: Option<f32>) -> Option<f32> {
        if action != Action::Social(sandbox_net::social::Social::Cool) {
            return None;
        }
        elapsed
            .map(|t| t - self.delay)
            .filter(|t| *t >= 0. && *t < self.duration)
    }
}
#[derive(Clone)]
pub struct WeaponBinding {
    pub item: u32,
    pub slot: sandbox_data::weapon_action::WeaponSlot,
    pub socket: &'static str,
    pub track: usize,
}
pub type ParticleVertex = ([f32; 3], [f32; 2], f32);
struct Gear {
    slot: u8,
    kind: u32,
    color: u16,
}
struct Appearance {
    name: String,
    hair: u16,
    health: u32,
    items: Vec<Gear>,
}
impl Part {
    pub fn effect_duration(&self) -> f32 {
        self.effect.as_ref().map_or(0., |e| {
            self.local.as_ref().map_or(1, |m| m.frame_count.max(1)) as f32 * e.interval_ms / 1000.
        })
    }
    pub fn opacity(&self, seconds: f32) -> f32 {
        let Some(effect) = &self.effect else {
            return 1.0;
        };
        if self.track == usize::MAX && seconds >= self.effect_duration() {
            return 0.;
        }
        let count = self.local.as_ref().map_or(1, |m| m.frame_count.max(1)) as f32;
        let frame = if self.track == usize::MAX {
            (seconds * 1000.0 / effect.interval_ms).min(count - 1.)
        } else {
            (seconds * 1000.0 / effect.interval_ms).rem_euclid(count)
        };
        if self
            .mesh
            .draw_keys
            .iter()
            .filter(|k| k.frame as f32 <= frame)
            .max_by_key(|k| k.frame)
            .is_some_and(|k| !k.visible)
        {
            return 0.0;
        }
        let before = self
            .mesh
            .transparency_keys
            .iter()
            .filter(|k| k.frame as f32 <= frame)
            .max_by_key(|k| k.frame);
        let after = self
            .mesh
            .transparency_keys
            .iter()
            .filter(|k| k.frame as f32 > frame)
            .min_by_key(|k| k.frame);
        let alpha = match (before, after) {
            (Some(a), Some(b)) => {
                a.alpha
                    + (b.alpha - a.alpha) * (frame - a.frame as f32) / (b.frame - a.frame) as f32
            }
            (Some(a), None) | (None, Some(a)) => a.alpha,
            _ => 1.0,
        };
        if alpha.is_finite() {
            alpha.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}
impl Character {
    pub fn load(assets: &mut Assets, body: u32) -> Result<Self> {
        Self::load_with_profession(assets, body, None, None)
    }
    pub fn load_preview(assets: &mut Assets, body: u32, profession: u16) -> Result<Self> {
        Self::load_with_profession(assets, body, Some(profession), None)
    }
    pub fn load_online(assets: &mut Assets, world: &sandbox_net::packet::World) -> Result<Self> {
        let body = match world.character.lookface % 10000 {
            1003 => 3,
            1004 => 4,
            2001 => 1,
            2002 => 2,
            _ => return Err("Unsupported server character body".into()),
        };
        let profession = match world.character.profession {
            10..=15 => 10,
            20..=25 => 20,
            40..=45 => 40,
            100..=145 => 100,
            _ => return Err("Unsupported server character profession".into()),
        };
        // Reject ambiguous equipment instead of selecting arbitrary item order.
        for slot in [1, 3, 4, 5, 9] {
            if world.items.iter().filter(|i| i.slot == slot).count() > 1 {
                return Err(format!("Duplicate server equipment slot {slot}").into());
            }
        }
        let appearance = Appearance {
            name: world.character.name.clone(),
            hair: world.character.hair,
            health: u32::from(world.character.health),
            items: world
                .items
                .iter()
                .map(|i| Gear {
                    slot: i.slot,
                    kind: i.kind,
                    color: i.color,
                })
                .collect(),
        };
        Self::load_with_profession(assets, body, Some(profession), Some(&appearance))
    }
    pub fn load_actor(assets: &mut Assets, spawn: &sandbox_net::actors::Spawn) -> Result<Self> {
        let human = spawn.human();
        let body = spawn.lookface % 1000;
        if body == 0 || human && !(1..=4).contains(&body) {
            return Err("Unsupported remote body/transform".into());
        }
        let slots = [9, 1, 3, 4, 5];
        let appearance = Appearance {
            name: spawn.name().to_owned(),
            hair: if human { spawn.hair } else { 0 },
            health: spawn.health,
            items: slots
                .into_iter()
                .zip(spawn.equipment)
                .filter(|(_, kind)| *kind != 0)
                .map(|(slot, kind)| Gear {
                    slot,
                    kind,
                    color: match slot {
                        1 => spawn.colors[0],
                        3 => spawn.colors[1],
                        5 => spawn.colors[2],
                        _ => 0,
                    },
                })
                .collect(),
        };
        let mut character = Self::load_with_profession(assets, body, None, Some(&appearance))?;
        if !human {
            let mut bytes = assets.read("ini/Monster.dat")?;
            sandbox_data::dat::decrypt(&mut bytes, 0);
            let definitions = SectionCatalog::parse(&bytes);
            if let Some(definition) = definitions.section(spawn.name()) {
                character.display_scale = definition
                    .first("ZoomPercent")
                    .unwrap_or("100")
                    .parse::<f32>()?
                    / 100.;
                character.maximum_health = definition.first("MaxLife").unwrap_or("0").parse()?;
            }
            if !(0.05..=10.).contains(&character.display_scale) {
                return Err("Invalid monster display scale".into());
            }
        }
        Ok(character)
    }
    fn load_with_profession(
        assets: &mut Assets,
        body: u32,
        profession: Option<u16>,
        online: Option<&Appearance>,
    ) -> Result<Self> {
        // Local display equipment, using the same level range as character.ini.
        // These are preview appearances, not server inventory grants.
        let equipment = match profession {
            None => None,
            Some(10) => Some((130_109, 420_239, 480_239)),
            Some(20) => Some((131_109, 410_339, 900_109)),
            Some(40) => Some((133_109, 500_329, 0)),
            Some(100) => Some((134_109, 421_339, 0)),
            _ => return Err("Invalid starting profession".into()),
        };
        if body == 0 || body > 999 || online.is_none() && !(1..=4).contains(&body) {
            return Err("--body must be 1, 2, 3 or 4".into());
        }
        let profile = SectionCatalog::parse(include_bytes!("../../../character.ini"));
        let profile = profile
            .section("Character")
            .ok_or("Character profile missing")?;
        let number = |key: &str| -> Result<u32> {
            if let Some(world) = online {
                let item = |slot| world.items.iter().find(|i| i.slot == slot);
                let armor = item(9).or_else(|| item(3));
                return Ok(match key {
                    "Armor" => armor.map_or(0, |i| i.kind),
                    "ArmorColor" => armor.map_or(0, |i| u32::from(i.color)),
                    "RightWeapon" => item(4).map_or(0, |i| i.kind),
                    "LeftWeapon" => item(5).map_or(0, |i| i.kind),
                    "Hair" => u32::from(world.hair),
                    "Health" => world.health,
                    "MaximumHealth" => 0, // Not present in user-info; do not invent it.
                    _ => return Err(format!("Unknown online appearance field {key}").into()),
                });
            }
            if let Some((armor, right, left)) = equipment {
                match key {
                    "Armor" => return Ok(armor),
                    "RightWeapon" => return Ok(right),
                    "LeftWeapon" => return Ok(left),
                    _ => {}
                }
            }
            Ok(profile
                .first(key)
                .ok_or_else(|| format!("Missing profile {key}"))?
                .parse()?)
        };
        let armor = SectionCatalog::parse(&assets.read("ini/armor.ini")?);
        let entry = armor
            .section(&(body * 1_000_000 + number("Armor")? / 10 * 10).to_string())
            .ok_or("Missing armor in armor.ini")?;
        let models = IdPathCatalog::parse(&assets.read("ini/3dobj.ini")?);
        let textures = IdPathCatalog::parse(&assets.read("ini/3dtexture.ini")?);
        let motions = IdPathCatalog::parse(&assets.read("ini/3dmotion.ini")?);
        let model_id = entry.first("Mesh0").ok_or("Missing Mesh0")?.parse()?;
        let texture_id: u32 = entry.first("Texture0").ok_or("Missing Texture0")?.parse()?;
        // Native armor dye selects the texture's hundreds digit; 2 is Black Tulip.
        // Keep the authored mesh and texture family for each class/body.
        let armor_color = number("ArmorColor")?;
        if !((2..=9).contains(&armor_color) || online.is_some() && armor_color == 0) {
            return Err("ArmorColor must be a native dye index from 2 to 9".into());
        }
        let texture_id = if armor_color == 0 {
            texture_id
        } else {
            texture_id / 1000 * 1000 + armor_color * 100 + texture_id % 100
        };
        let doc = C3Document::parse(
            &assets.read(models.get(model_id).ok_or("Body model missing")?.as_str())?,
        )?;
        let index = doc
            .meshes
            .iter()
            .position(|m| m.name == "v_body")
            .or_else(|| (body > 4 && !doc.meshes.is_empty()).then_some(0))
            .ok_or("Body mesh missing")?;
        let mesh = doc.meshes[index].clone();
        let right = number("RightWeapon")?;
        let left = number("LeftWeapon")?;
        let weapon_action =
            sandbox_data::weapon_action::resolve_weapon_action(Some(right), Some(left));
        let mut motion = |action: Action| -> Result<C3Document> {
            let path = std::iter::once(action)
                .chain(action.paired_action())
                .flat_map(|action| {
                    let action = action.catalog_id();
                    let keys = [
                        body * 1_000_000 + weapon_action * 1000 + action,
                        1_000_000 + weapon_action * 1000 + action,
                        body * 1_000_000 + action,
                        1_000_000 + action,
                    ];
                    keys.into_iter()
                        .filter(move |key| body <= 4 || key / 1_000_000 == body)
                })
                .find_map(|key| motions.get(key))
                .or_else(|| {
                    (body > 4)
                        .then(|| motions.get(body * 1_000_000 + 100))
                        .flatten()
                })
                .ok_or("Body action missing")?;
            Ok(C3Document::parse(&assets.read(path.as_str())?)?)
        };
        let actions = Action::ALL
            .into_iter()
            .map(&mut motion)
            .collect::<Result<Vec<_>>>()?;
        let mut parts = vec![Part {
            mesh,
            texture: textures
                .get(texture_id)
                .ok_or("Body texture missing")?
                .as_str()
                .to_owned(),
            local: None,
            track: index,
            effect: None,
        }];
        let effects = crate::weapon_effects::Catalog::load(assets)?;
        let mut particles = Vec::new();
        let mut weapons = Vec::new();
        let head = online.and_then(|w| w.items.iter().find(|i| i.slot == 1));
        // Earrings/coronets have no 117/118 mesh family in the supplied
        // armet catalog. Retain the server hairstyle for this initial view.
        // Their native display rule remains a separate parity check.
        let head = head.filter(|h| ![117, 118].contains(&(h.kind / 1000)));
        let head_key = if let Some(head) = head {
            body * 1_000_000 + head.kind / 10 * 10
        } else if number("Hair")? != 0 {
            body * 1_000_000 + 119_000 + number("Hair")?
        } else {
            0
        };
        for (catalog, key, attachment, slot) in [
            ("ini/armet.ini", head_key, "v_armet", None),
            (
                "ini/weapon.ini",
                right,
                sandbox_data::weapon_action::weapon_socket(
                    right,
                    sandbox_data::weapon_action::WeaponSlot::Main,
                ),
                Some(sandbox_data::weapon_action::WeaponSlot::Main),
            ),
            (
                "ini/weapon.ini",
                left,
                sandbox_data::weapon_action::weapon_socket(
                    left,
                    sandbox_data::weapon_action::WeaponSlot::Off,
                ),
                Some(sandbox_data::weapon_action::WeaponSlot::Off),
            ),
        ] {
            if key == 0 {
                continue;
            }
            let definition = SectionCatalog::parse(&assets.read(catalog)?);
            let entry = definition
                .section(&key.to_string())
                .ok_or_else(|| format!("Missing part {key} in {catalog}"))?;
            let model = entry.first("Mesh0").ok_or("Part Mesh0 missing")?.parse()?;
            let mut texture: u32 = entry
                .first("Texture0")
                .ok_or("Part Texture0 missing")?
                .parse()?;
            if catalog == "ini/armet.ini"
                && let Some(head) = head
                && head.color != 0
            {
                if !(2..=9).contains(&head.color) {
                    return Err("Invalid server headgear dye".into());
                }
                texture = texture / 1000 * 1000 + u32::from(head.color) * 100 + texture % 100;
            }
            let part = C3Document::parse(
                &assets.read(models.get(model).ok_or("Part model missing")?.as_str())?,
            )?;
            let track = doc
                .meshes
                .iter()
                .position(|m| m.name == attachment)
                .ok_or("Attachment missing")?;
            parts.push(Part {
                mesh: part.meshes.first().ok_or("Empty part")?.clone(),
                texture: textures
                    .get(texture)
                    .ok_or("Part texture missing")?
                    .as_str()
                    .to_owned(),
                local: Some(part.motions.first().ok_or("Part motion missing")?.clone()),
                track,
                effect: None,
            });
            if catalog == "ini/weapon.ini" {
                weapons.push(WeaponBinding {
                    item: key,
                    slot: slot.ok_or("Missing weapon slot")?,
                    socket: attachment,
                    track,
                });
                let (meshes, emitters) = effects.parts(assets, key, track, &textures)?;
                parts.extend(meshes);
                particles.extend(emitters);
            }
        }
        let timing = assets.read("ini/Action.dat")?;
        let read = |offset: usize| -> Option<u32> {
            Some(u32::from_le_bytes(
                timing.get(offset..offset + 4)?.try_into().ok()?,
            ))
        };
        let count = read(0).ok_or("Action.dat header missing")? as usize;
        if count > 1_000_000 || timing.len() < 4 + count * 20 {
            return Err("Action.dat truncated".into());
        }
        let intervals = Action::ALL.map(|action| {
            std::iter::once(action)
                .chain(action.paired_action())
                .flat_map(|action| {
                    let action = action.catalog_id();
                    [
                        body * 1_000_000 + weapon_action * 1000 + action,
                        999_000_000 + weapon_action * 1000 + action,
                        body * 1_000_000 + 999_000 + action,
                        999_999_000 + action,
                    ]
                })
                .find_map(|key| {
                    (0..count)
                        .find(|i| read(4 + i * 20 + 4) == Some(key))
                        .and_then(|i| read(4 + i * 20 + 12))
                })
                .unwrap_or(33)
                .max(5) as f32
        });
        for action in &actions {
            for part in &parts {
                if part.track >= action.motions.len() {
                    return Err("Missing attachment motion track".into());
                }
            }
        }
        let armor_kind = number("Armor")?;
        let cool = if online.is_some() || armor_kind % 10 == 9 {
            let class = profession
                .map(u32::from)
                .unwrap_or(match armor_kind / 1000 {
                    130 => 10,
                    131 => 20,
                    133 => 40,
                    134 => 100,
                    _ => 0,
                });
            let name = match class {
                10..=15 => Some("warrior"),
                20..=25 => Some("fighter"),
                40..=45 => Some("archer"),
                100..=145 => Some("taoist"),
                _ => None,
            };
            if let Some(name) = name {
                Some(CoolEffect::load(
                    assets,
                    &effects,
                    &textures,
                    format!("{name}-s"),
                )?)
            } else {
                None
            }
        } else {
            None
        };
        let cool_full = cool
            .as_ref()
            .map(|c| {
                CoolEffect::load(
                    assets,
                    &effects,
                    &textures,
                    c.name.trim_end_matches("-s").to_owned(),
                )
            })
            .transpose()?;
        Ok(Self {
            display_scale: 1.,
            cool,
            cool_full,
            server_owned: online.is_some(),
            parts,
            particles,
            weapons,
            actions,
            intervals,
            body_id: body,
            weapon_action,
            profession,
            name: online.map_or_else(
                || profile.first("Name").unwrap_or("dek").to_owned(),
                |w| w.name.clone(),
            ),
            guild: if online.is_some() {
                String::new()
            } else {
                profile.first("Guild").unwrap_or("").to_owned()
            },
            guild_rank: if online.is_some() {
                String::new()
            } else {
                profile.first("GuildRank").unwrap_or("").to_owned()
            },
            health: number("Health")?,
            maximum_health: number("MaximumHealth")?,
        })
    }
    pub fn textures(&self) -> impl Iterator<Item = &str> {
        self.parts
            .iter()
            .map(|p| p.texture.as_str())
            .chain(self.particles.iter().map(|p| p.texture.as_str()))
            .chain(self.cool.iter().chain(self.cool_full.iter()).flat_map(|c| {
                c.parts
                    .iter()
                    .map(|p| p.texture.as_str())
                    .chain(c.particles.iter().map(|p| p.texture.as_str()))
            }))
    }
    pub fn cool_sample(
        &self,
        action: Action,
        elapsed: Option<f32>,
        echo: Option<sandbox_net::movement::CoolEcho>,
    ) -> Option<(&CoolEffect, f32)> {
        let (effect, elapsed) = if self.server_owned {
            let echo = echo?;
            let family = |p: u16| match p / 10 {
                1 => Some(1),
                2 => Some(2),
                4 => Some(4),
                10..=15 => Some(10),
                _ => None,
            };
            if family(u16::from(echo.profession)).is_none()
                || family(u16::from(echo.profession)) != family(self.profession?)
            {
                return None;
            }
            (
                if echo.full_set {
                    self.cool_full.as_ref()?
                } else {
                    self.cool.as_ref()?
                },
                Some(echo.started.elapsed().as_secs_f32()),
            )
        } else {
            (self.cool.as_ref()?, elapsed)
        };
        effect.sample(action, elapsed).map(|t| (effect, t))
    }
    pub fn profession_name(&self) -> &'static str {
        match self.profession {
            Some(10) => "Trojan",
            Some(20) => "Warrior",
            Some(40) => "Archer",
            Some(100) => "Taoist",
            _ => "Scene profile",
        }
    }
    pub fn step_durations(&self) -> [std::time::Duration; 4] {
        [
            Action::WalkLeft,
            Action::WalkRight,
            Action::RunLeft,
            Action::RunRight,
        ]
        .map(|action| self.duration(action))
    }
    pub fn duration(&self, action: Action) -> std::time::Duration {
        let action = action.index();
        std::time::Duration::from_secs_f32(
            self.actions[action].motions[self.parts[0].track]
                .frame_count
                .max(1) as f32
                * self.intervals[action]
                / 1000.0,
        )
    }
    pub fn particle_vertices(
        &self,
        effect: &crate::weapon_effects::ParticleEffect,
        seconds: f32,
        action: Action,
        facing: f32,
        progress: Option<f32>,
    ) -> Vec<ParticleVertex> {
        self.particles_in_view(
            effect,
            seconds,
            action,
            (facing, progress, -std::f32::consts::FRAC_PI_4),
        )
    }
    pub fn portrait_particles(
        &self,
        effect: &crate::weapon_effects::ParticleEffect,
        seconds: f32,
    ) -> Vec<ParticleVertex> {
        self.particles_in_view(effect, seconds, Action::Idle, (0.0, None, 0.0))
    }
    fn particles_in_view(
        &self,
        effect: &crate::weapon_effects::ParticleEffect,
        seconds: f32,
        action: Action,
        view: (f32, Option<f32>, f32),
    ) -> Vec<ParticleVertex> {
        let (facing, progress, tilt) = view;
        let action = action.index();
        let track = &self.actions[action].motions[if effect.track == usize::MAX {
            0
        } else {
            effect.track
        }];
        let frame = progress.map_or_else(
            || {
                (seconds * 1000.0 / self.intervals[action])
                    .rem_euclid(track.frame_count.max(1) as f32)
            },
            |p| step_frame(p, track.frame_count),
        );
        let index =
            (seconds * 1000.0 / effect.timing.interval_ms) as usize % effect.system.frames.len();
        let sample = &effect.system.frames[index];
        if effect.track == usize::MAX
            && seconds * 1000. / effect.timing.interval_ms >= effect.system.frames.len() as f32
        {
            return Vec::new();
        }
        let matrix = if effect.track == usize::MAX {
            sample.matrix
        } else {
            sample.matrix.multiply(track.matrix_at(0, frame))
        };
        let (s, c) = facing.sin_cos();
        let (ts, tc) = tilt.sin_cos();
        let rows = effect.system.rows;
        let cell = 1.0 / rows as f32;
        let mut result = Vec::with_capacity(sample.particles.len() * 6);
        for particle in &sample.particles {
            let p = matrix.transform_point(particle.position);
            let x = p.x * c - p.y * s;
            let y = p.x * s + p.y * c;
            let center = [
                x * 0.75,
                (y * ts + p.z * tc) * 0.75,
                (y * tc - p.z * ts) * 0.75,
            ];
            let radius = particle.size * 0.75;
            let tile = (particle.age.clamp(0.0, 1.0) * (rows * rows - 1) as f32).floor() as u32;
            let u = (tile % rows) as f32 * cell;
            let v = (tile / rows) as f32 * cell;
            for (dx, dy, uv) in [
                (-1.0, -1.0, [u, v]),
                (1.0, -1.0, [u + cell, v]),
                (1.0, 1.0, [u + cell, v + cell]),
                (-1.0, -1.0, [u, v]),
                (1.0, 1.0, [u + cell, v + cell]),
                (-1.0, 1.0, [u, v + cell]),
            ] {
                result.push((
                    [center[0] + dx * radius, center[1] + dy * radius, center[2]],
                    uv,
                    1.0,
                ));
            }
        }
        result
    }
    pub fn vertices(
        &self,
        part: &Part,
        seconds: f32,
        action: Action,
        facing: f32,
        progress: Option<f32>,
    ) -> Vec<([f32; 3], [f32; 2])> {
        self.vertices_in_view(
            part,
            seconds,
            action,
            (facing, progress, -std::f32::consts::FRAC_PI_4),
        )
    }
    pub fn portrait_vertices(&self, part: &Part, seconds: f32) -> Vec<([f32; 3], [f32; 2])> {
        self.vertices_in_view(part, seconds, Action::Idle, (0.0, None, 0.0))
    }
    fn vertices_in_view(
        &self,
        part: &Part,
        seconds: f32,
        action: Action,
        view: (f32, Option<f32>, f32),
    ) -> Vec<([f32; 3], [f32; 2])> {
        let (facing, progress, tilt) = view;
        let action = action.index();
        let track = &self.actions[action].motions[if part.track == usize::MAX {
            0
        } else {
            part.track
        }];
        let frame = progress.map_or_else(
            || (seconds * 1000.0 / self.intervals[action]) % track.frame_count.max(1) as f32,
            |p| step_frame(p, track.frame_count),
        );
        let motion = part.local.as_ref().unwrap_or(track);
        let attachment = if part.local.is_some() && part.track != usize::MAX {
            track.matrix_at(0, frame)
        } else {
            Matrix4::IDENTITY
        };
        let local_frame = part.effect.as_ref().map_or(frame, |effect| {
            if part.track == usize::MAX {
                (seconds * 1000.0 / effect.interval_ms)
                    .min(motion.frame_count.saturating_sub(1) as f32)
            } else {
                (seconds * 1000.0 / effect.interval_ms).rem_euclid(motion.frame_count.max(1) as f32)
            }
        });
        let palette: Vec<Matrix4> = (0..motion.bone_count)
            .map(|b| {
                part.mesh
                    .initial_matrix
                    .multiply(motion.matrix_at(b, local_frame))
                    .multiply(attachment)
            })
            .collect();
        let (s, c) = facing.sin_cos();
        let (ts, tc) = tilt.sin_cos();
        let fallback = part.mesh.initial_matrix.multiply(attachment);
        let texture_offset = if part.effect.is_some() {
            part.mesh.texture_offset_at(local_frame)
        } else {
            Default::default()
        };
        part.mesh
            .vertices
            .iter()
            .map(|v| {
                let transform = (0..2)
                    .find(|i| v.bone_weights[*i] > 0.0)
                    .and_then(|i| palette.get(v.bone_indices[i] as usize))
                    .unwrap_or(&fallback);
                let p = transform.transform_point(v.position);
                let rotated = Vector3 {
                    x: p.x * c - p.y * s,
                    y: p.x * s + p.y * c,
                    z: p.z,
                };
                (
                    [
                        rotated.x * 0.75 * self.display_scale,
                        (rotated.y * ts + rotated.z * tc) * 0.75 * self.display_scale,
                        (rotated.y * tc - rotated.z * ts) * 0.75 * self.display_scale,
                    ],
                    [
                        v.texture_coordinate.x + texture_offset.x,
                        v.texture_coordinate.y + texture_offset.y,
                    ],
                )
            })
            .collect()
    }
}

// Foot clips are finite segments. At 100%, hold the last authored frame;
// subtracting f32::EPSILON from a larger frame count can round back to that
// count, which the C3 reader wraps to zero.
fn step_frame(progress: f32, count: u32) -> f32 {
    (progress.clamp(0.0, 1.0) * count.max(1) as f32).min(count.saturating_sub(1) as f32)
}
#[cfg(test)]
mod step_frame_tests {
    use super::*;
    #[test]
    fn completed_foot_and_attachment_tracks_never_wrap_to_the_first_frame() {
        for count in [0, 1, 2, 8, 16, 32, 120, 1024] {
            assert_eq!(step_frame(0.0, count), 0.0);
            assert_eq!(step_frame(1.0, count), count.saturating_sub(1) as f32);
            assert!(step_frame(0.99999, count) < count.max(1) as f32);
        }
    }
}
