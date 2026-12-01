// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use crate::action::Action;
use crate::assets::{Assets, Result};
use sandbox_data::{
    c3::{C3Document, C3Mesh, C3Motion, Matrix4, Vector3},
    ini::{IdPathCatalog, SectionCatalog},
};

pub struct Part {
    pub mesh: C3Mesh,
    pub texture: String,
    pub(crate) local: Option<C3Motion>,
    pub(crate) track: usize,
    pub(crate) effect: Option<crate::weapon_effects::Timing>,
}
pub struct Character {
    pub parts: Vec<Part>,
    pub particles: Vec<crate::weapon_effects::ParticleEffect>,
    pub weapons: Vec<WeaponBinding>,
    actions: Vec<C3Document>,
    intervals: [f32; 6],
    pub body_id: u32,
    pub weapon_action: u32,
    pub profession: Option<u16>,
    pub name: String,
    pub guild: String,
    pub guild_rank: String,
    pub health: u32,
    pub maximum_health: u32,
}
pub struct WeaponBinding {
    pub item: u32,
    pub slot: sandbox_data::weapon_action::WeaponSlot,
    pub socket: &'static str,
    pub track: usize,
}
pub type ParticleVertex = ([f32; 3], [f32; 2], f32);
impl Part {
    pub fn opacity(&self, seconds: f32) -> f32 {
        let Some(effect) = &self.effect else {
            return 1.0;
        };
        let frame = (seconds * 1000.0 / effect.interval_ms)
            .rem_euclid(self.local.as_ref().map_or(1, |m| m.frame_count.max(1)) as f32);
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
        Self::load_with_profession(assets, body, None)
    }
    pub fn load_preview(assets: &mut Assets, body: u32, profession: u16) -> Result<Self> {
        Self::load_with_profession(assets, body, Some(profession))
    }
    fn load_with_profession(
        assets: &mut Assets,
        body: u32,
        profession: Option<u16>,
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
        if !(1..=4).contains(&body) {
            return Err("--body must be 1, 2, 3 or 4".into());
        }
        let profile = SectionCatalog::parse(include_bytes!("../../../character.ini"));
        let profile = profile
            .section("Character")
            .ok_or("Character profile missing")?;
        let number = |key: &str| -> Result<u32> {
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
        if !(2..=9).contains(&armor_color) {
            return Err("ArmorColor must be a native dye index from 2 to 9".into());
        }
        let texture_id = texture_id / 1000 * 1000 + armor_color * 100 + texture_id % 100;
        let doc = C3Document::parse(
            &assets.read(models.get(model_id).ok_or("Body model missing")?.as_str())?,
        )?;
        let index = doc
            .meshes
            .iter()
            .position(|m| m.name == "v_body")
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
                    [
                        body * 1_000_000 + weapon_action * 1000 + action,
                        1_000_000 + weapon_action * 1000 + action,
                        body * 1_000_000 + action,
                        1_000_000 + action,
                    ]
                })
                .find_map(|key| motions.get(key))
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
        for (catalog, key, attachment, slot) in [
            (
                "ini/armet.ini",
                body * 1_000_000 + 119_000 + number("Hair")?,
                "v_armet",
                None,
            ),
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
            let texture = entry
                .first("Texture0")
                .ok_or("Part Texture0 missing")?
                .parse()?;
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
        Ok(Self {
            parts,
            particles,
            weapons,
            actions,
            intervals,
            body_id: body,
            weapon_action,
            profession,
            name: profile.first("Name").unwrap_or("dek").to_owned(),
            guild: profile.first("Guild").unwrap_or("").to_owned(),
            guild_rank: profile.first("GuildRank").unwrap_or("").to_owned(),
            health: number("Health")?,
            maximum_health: number("MaximumHealth")?,
        })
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
        let action = action.index();
        let track = &self.actions[action].motions[effect.track];
        let frame = progress.map_or_else(
            || {
                (seconds * 1000.0 / self.intervals[action])
                    .rem_euclid(track.frame_count.max(1) as f32)
            },
            |p| {
                (p.clamp(0.0, 1.0) * track.frame_count.max(1) as f32)
                    .min(track.frame_count.max(1) as f32 - f32::EPSILON)
            },
        );
        let index =
            (seconds * 1000.0 / effect.timing.interval_ms) as usize % effect.system.frames.len();
        let sample = &effect.system.frames[index];
        let matrix = sample.matrix.multiply(track.matrix_at(0, frame));
        let (s, c) = facing.sin_cos();
        let (ts, tc) = (-std::f32::consts::FRAC_PI_4).sin_cos();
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
        let action = action.index();
        let track = &self.actions[action].motions[part.track];
        let frame = progress.map_or_else(
            || (seconds * 1000.0 / self.intervals[action]) % track.frame_count.max(1) as f32,
            |p| {
                (p.clamp(0.0, 1.0) * track.frame_count.max(1) as f32)
                    .min(track.frame_count.max(1) as f32 - f32::EPSILON)
            },
        );
        let motion = part.local.as_ref().unwrap_or(track);
        let attachment = if part.local.is_some() {
            track.matrix_at(0, frame)
        } else {
            Matrix4::IDENTITY
        };
        let local_frame = part.effect.as_ref().map_or(frame, |effect| {
            (seconds * 1000.0 / effect.interval_ms).rem_euclid(motion.frame_count.max(1) as f32)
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
        let (ts, tc) = (-std::f32::consts::FRAC_PI_4).sin_cos();
        let fallback = part.mesh.initial_matrix.multiply(attachment);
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
                        rotated.x * 0.75,
                        (rotated.y * ts + rotated.z * tc) * 0.75,
                        (rotated.y * tc - rotated.z * ts) * 0.75,
                    ],
                    if part.effect.is_some() && part.mesh.texture_rows > 1 {
                        let rows = part.mesh.texture_rows.min(256);
                        let tile = part
                            .mesh
                            .texture_keys
                            .iter()
                            .filter(|key| key.frame as f32 <= local_frame)
                            .max_by_key(|key| key.frame)
                            .map_or(0, |key| key.texture.max(0) as u32)
                            % (rows * rows);
                        [
                            (v.texture_coordinate.x + (tile % rows) as f32) / rows as f32,
                            (v.texture_coordinate.y + (tile / rows) as f32) / rows as f32,
                        ]
                    } else {
                        [v.texture_coordinate.x, v.texture_coordinate.y]
                    },
                )
            })
            .collect()
    }
}
