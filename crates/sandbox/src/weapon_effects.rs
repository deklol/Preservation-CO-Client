//! Super weapon attachments from the supplied 5065 effect catalogs.
use crate::{
    assets::{Assets, Result},
    character::Part,
};
use sandbox_data::{
    c3::C3Document,
    ini::{IdPathCatalog, SectionCatalog},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    Alpha,
    Additive,
    ColorAdditive,
}
#[derive(Clone)]
pub struct Timing {
    pub interval_ms: f32,
    pub blend: Blend,
}
#[derive(Clone)]
pub struct ParticleEffect {
    pub system: sandbox_data::c3::C3ParticleSystem,
    pub texture: String,
    pub track: usize,
    pub timing: Timing,
}
pub struct Catalog {
    definitions: SectionCatalog,
    objects: IdPathCatalog,
}
impl Catalog {
    pub fn load(assets: &mut Assets) -> Result<Self> {
        Ok(Self {
            definitions: SectionCatalog::parse(&assets.read("ini/3DEffect.ini")?),
            objects: IdPathCatalog::parse(&assets.read("ini/3DEffectObj.ini")?),
        })
    }
    pub fn parts(
        &self,
        assets: &mut Assets,
        item: u32,
        track: usize,
        textures: &IdPathCatalog,
    ) -> Result<(Vec<Part>, Vec<ParticleEffect>)> {
        if item % 10 != 9 {
            return Ok((Vec::new(), Vec::new()));
        }
        let direct = item.to_string();
        let alias = match item {
            420_239 => "Swordeffect120",
            480_239 => "Stick120",
            420_339 => "Swordeffect130",
            480_339 => "Stick130",
            421_339 => "Lightsword130",
            500_329 => "Bow130",
            900_109 => "900x09",
            _ => direct.as_str(),
        };
        let Some(entry) = self
            .definitions
            .section(&direct)
            .or_else(|| self.definitions.section(alias))
        else {
            return Ok((Vec::new(), Vec::new()));
        };
        self.named(assets, &entry.name, track, textures)
    }
    pub fn named(
        &self,
        assets: &mut Assets,
        name: &str,
        track: usize,
        textures: &IdPathCatalog,
    ) -> Result<(Vec<Part>, Vec<ParticleEffect>)> {
        let entry = self
            .definitions
            .section(name)
            .ok_or("Missing named effect")?;
        let number = |key: &str| -> Result<u32> {
            Ok(entry
                .first(key)
                .ok_or_else(|| format!("Missing effect {key}"))?
                .parse()?)
        };
        let amount = number("Amount")?;
        if amount > 16 {
            return Err("Too many weapon effect layers".into());
        }
        let interval_ms = number("FrameInterval")?.clamp(5, 1000) as f32;
        let mut parts = Vec::new();
        let mut particles = Vec::new();
        let mut ribbon_matrices = 0usize;
        for i in 0..amount {
            let object = number(&format!("EffectId{i}"))?;
            let texture = number(&format!("TextureId{i}"))?;
            let blend = match (number(&format!("ASB{i}"))?, number(&format!("ADB{i}"))?) {
                (5, 6) => Blend::Alpha,
                (5, 2 | 7) => Blend::Additive,
                (3, 2 | 7) => Blend::ColorAdditive,
                mode => return Err(format!("Unsupported weapon effect blend {mode:?}").into()),
            };
            let doc = C3Document::parse(
                &assets.read(
                    self.objects
                        .get(object)
                        .ok_or("Effect model missing")?
                        .as_str(),
                )?,
            )?;
            let texture = textures
                .get(texture)
                .ok_or("Effect texture missing")?
                .as_str()
                .to_owned();
            for shape in &doc.shapes {
                ribbon_matrices = ribbon_matrices.saturating_add(
                    shape
                        .matrices
                        .len()
                        .saturating_mul(shape.segments as usize + 1),
                );
                if ribbon_matrices > 262144 {
                    return Err("Effect ribbon history exceeds budget".into());
                }
                let (mesh, motion) = shape.ribbon()?;
                parts.push(Part {
                    mesh,
                    texture: texture.clone(),
                    local: Some(motion),
                    track,
                    effect: Some(Timing { interval_ms, blend }),
                });
            }
            for system in doc.particles {
                particles.push(ParticleEffect {
                    system,
                    texture: texture.clone(),
                    track,
                    timing: Timing { interval_ms, blend },
                });
            }
            for (index, mesh) in doc.meshes.into_iter().enumerate() {
                let motion = doc
                    .motions
                    .get(index)
                    .or_else(|| doc.motions.first())
                    .ok_or("Effect motion missing")?
                    .clone();
                parts.push(Part {
                    mesh,
                    texture: texture.clone(),
                    local: Some(motion),
                    track,
                    effect: Some(Timing { interval_ms, blend }),
                });
            }
        }
        if parts.is_empty() && particles.is_empty() {
            return Err("Super weapon effect has no meshes".into());
        }
        println!(
            "Original effect {name}: {} mesh layers, {} particle layers",
            parts.len(),
            particles.len()
        );
        Ok((parts, particles))
    }
    pub fn delay(&self, name: &str) -> Result<f32> {
        let delay: u32 = self
            .definitions
            .section(name)
            .and_then(|s| s.first("Delay"))
            .ok_or("Missing effect delay")?
            .parse()?;
        if delay > 60_000 {
            return Err("Effect delay exceeds limit".into());
        }
        Ok(delay as f32 / 1000.)
    }
}
