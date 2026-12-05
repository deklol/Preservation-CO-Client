//! Authored stationary map effects. Trigger portals remain network/DMap owned.
use crate::{
    assets::{Assets, Result},
    character::{Part, ParticleVertex},
    paperdoll::Batch,
    weapon_effects::{self, ParticleEffect},
};
use sandbox_data::{c3::Vector3, ini::IdPathCatalog, map::DMap};
use std::sync::Arc;
pub struct Model {
    pub name: String,
    parts: Vec<Part>,
    particles: Vec<ParticleEffect>,
}
pub struct Instance {
    pub position: [f32; 2],
    pub model: Arc<Model>,
}
pub fn load(assets: &mut Assets, map: &DMap) -> Result<Vec<Instance>> {
    if map.portals.is_empty() {
        return Ok(Vec::new());
    }
    if map.portals.len() > 1024 {
        return Err("Too many stationary portal effects".into());
    }
    let catalog = weapon_effects::Catalog::load(assets)?;
    let textures = IdPathCatalog::parse(&assets.read("ini/3DTexture.ini")?);
    // Conquer.exe 0x48cc76 reads each 12-byte DMap portal and creates
    // the Exit effect at its projected coordinates, with persistent looping.
    // It does not use the decorative wave/flying DMap effects as portals.
    let (parts, particles) = catalog.named(assets, "Exit", 0, &textures)?;
    let model = Arc::new(Model {
        name: "Exit".into(),
        parts,
        particles,
    });
    let mut instances = Vec::new();
    for portal in &map.portals {
        if portal.x < 0
            || portal.y < 0
            || portal.x as u32 >= map.width
            || portal.y as u32 >= map.height
        {
            return Err("Portal effect position outside map".into());
        }
        instances.push(Instance {
            position: [portal.x as f32, portal.y as f32],
            model: model.clone(),
        });
    }
    Ok(instances)
}
fn project(p: Vector3, rotation: f32) -> [f32; 3] {
    let (rs, rc) = rotation.sin_cos();
    let p = Vector3 {
        x: p.x * rc - p.y * rs,
        y: p.x * rs + p.y * rc,
        z: p.z,
    };
    let (s, c) = (-std::f32::consts::FRAC_PI_4).sin_cos();
    [
        p.x * 0.75,
        (p.y * s + p.z * c) * 0.75,
        (p.y * c - p.z * s) * 0.75,
    ]
}
impl Model {
    pub fn textures(&self) -> impl Iterator<Item = &str> {
        self.parts
            .iter()
            .map(|p| p.texture.as_str())
            .chain(self.particles.iter().map(|p| p.texture.as_str()))
    }
    pub fn sample(&self, seconds: f32) -> Vec<Batch> {
        Self::sample_parts(&self.parts, &self.particles, seconds, true)
    }
    /// Standalone effect geometry has no actor skeleton, size or facing.
    pub fn sample_parts(
        parts: &[Part],
        particles: &[ParticleEffect],
        seconds: f32,
        looping: bool,
    ) -> Vec<Batch> {
        Self::sample_oriented(parts, particles, seconds, looping, 0.)
    }
    pub fn sample_oriented(
        parts: &[Part],
        particles: &[ParticleEffect],
        seconds: f32,
        looping: bool,
        rotation: f32,
    ) -> Vec<Batch> {
        let mut batches = Vec::new();
        for part in parts {
            let seconds = if looping && part.track == usize::MAX {
                seconds.rem_euclid(part.effect_duration().max(0.001))
            } else {
                seconds
            };
            let opacity = part.opacity(seconds);
            if opacity <= 0. {
                continue;
            }
            let Some(motion) = &part.local else {
                continue;
            };
            let timing = part
                .effect
                .as_ref()
                .expect("Map effects have authored timing");
            let frame = if looping {
                (seconds * 1000. / timing.interval_ms).rem_euclid(motion.frame_count.max(1) as f32)
            } else {
                (seconds * 1000. / timing.interval_ms)
                    .clamp(0., motion.frame_count.saturating_sub(1) as f32)
            };
            let palette: Vec<_> = (0..motion.bone_count)
                .map(|bone| {
                    part.mesh
                        .initial_matrix
                        .multiply(motion.matrix_at(bone, frame))
                })
                .collect();
            let offset = part.mesh.texture_offset_at(frame);
            let vertices: Vec<ParticleVertex> = part
                .mesh
                .opaque_indices
                .iter()
                .chain(&part.mesh.alpha_indices)
                .map(|index| {
                    let v = &part.mesh.vertices[*index as usize];
                    let matrix = (0..2)
                        .find(|i| v.bone_weights[*i] > 0.)
                        .and_then(|i| palette.get(v.bone_indices[i] as usize))
                        .unwrap_or(&part.mesh.initial_matrix);
                    (
                        project(matrix.transform_point(v.position), rotation),
                        [
                            v.texture_coordinate.x + offset.x,
                            v.texture_coordinate.y + offset.y,
                        ],
                        opacity,
                    )
                })
                .collect();
            batches.push(Batch {
                texture: part.texture.clone(),
                vertices,
                blend: timing.blend,
            });
        }
        for effect in particles {
            let index = (seconds * 1000. / effect.timing.interval_ms) as usize;
            if !looping && index >= effect.system.frames.len() {
                continue;
            }
            let index = index % effect.system.frames.len();
            let sample = &effect.system.frames[index];
            let rows = effect.system.rows.clamp(1, 256);
            let cell = 1. / rows as f32;
            let mut vertices = Vec::new();
            for particle in &sample.particles {
                let center = project(sample.matrix.transform_point(particle.position), rotation);
                let radius = particle.size * 0.75;
                let tile = (particle.age.clamp(0., 1.) * (rows * rows - 1) as f32).floor() as u32;
                let (u, v) = ((tile % rows) as f32 * cell, (tile / rows) as f32 * cell);
                for (dx, dy, uv) in [
                    (-1., -1., [u, v]),
                    (1., -1., [u + cell, v]),
                    (1., 1., [u + cell, v + cell]),
                    (-1., -1., [u, v]),
                    (1., 1., [u + cell, v + cell]),
                    (-1., 1., [u, v + cell]),
                ] {
                    vertices.push((
                        [center[0] + dx * radius, center[1] + dy * radius, center[2]],
                        uv,
                        1.,
                    ));
                }
            }
            batches.push(Batch {
                texture: effect.texture.clone(),
                vertices,
                blend: effect.timing.blend,
            });
        }
        batches
    }
    pub fn export(&self, assets: &mut Assets, directory: &std::path::Path) -> Result<()> {
        for i in 0..6 {
            let mut batches = self.sample(i as f32 * 0.164);
            for batch in &mut batches {
                for (p, _, _) in &mut batch.vertices {
                    p[0] += 128.;
                    p[1] += 150.;
                }
            }
            crate::paperdoll::render_batches(assets, batches, [256, 256])?
                .save(directory.join(format!("{}-{i}.png", self.name)))?;
        }
        Ok(())
    }
}
