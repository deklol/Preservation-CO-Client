//! Native idle portrait geometry shared by GPU rendering and headless evidence.
use crate::{
    action::Action,
    assets::{Assets, Result},
    character::Character,
    weapon_effects::Blend,
};
use image::RgbaImage;
pub const SIZE: [u32; 2] = [140, 195];
pub const ORIGIN: [i64; 2] = [51, 160];
#[derive(Clone, Copy)]
pub struct Fit {
    scale: f32,
    offset: [f32; 2],
}
impl Fit {
    pub fn new(character: &Character) -> Result<Self> {
        let mut bounds = [
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        ];
        // Fit the idle cycle once. Per-frame refitting would make breathing resize the body.
        for sample in 0..32 {
            let seconds = character.duration(Action::Idle).as_secs_f32() * sample as f32 / 32.0;
            for part in character.parts.iter().filter(|p| p.effect.is_none()) {
                for (p, _) in character.portrait_vertices(part, seconds) {
                    bounds[0] = bounds[0].min(p[0]);
                    bounds[1] = bounds[1].min(p[1]);
                    bounds[2] = bounds[2].max(p[0]);
                    bounds[3] = bounds[3].max(p[1]);
                }
            }
        }
        Self::from_bounds(bounds)
    }
    fn from_bounds(bounds: [f32; 4]) -> Result<Self> {
        if !bounds.iter().all(|v| v.is_finite()) || bounds[2] < bounds[0] || bounds[3] < bounds[1] {
            return Err("Invalid equipment portrait bounds".into());
        }
        let scale = ((SIZE[0] as f32 - 8.0) / (bounds[2] - bounds[0]).max(1.0))
            .min((SIZE[1] as f32 - 8.0) / (bounds[3] - bounds[1]).max(1.0));
        Ok(Self {
            scale,
            offset: [
                (SIZE[0] as f32 - (bounds[2] - bounds[0]) * scale) * 0.5 - bounds[0] * scale,
                (SIZE[1] as f32 - (bounds[3] - bounds[1]) * scale) * 0.5 - bounds[1] * scale,
            ],
        })
    }
    fn vertex(self, p: [f32; 3], uv: [f32; 2], opacity: f32) -> crate::character::ParticleVertex {
        (
            [
                p[0] * self.scale + self.offset[0],
                p[1] * self.scale + self.offset[1],
                p[2],
            ],
            uv,
            opacity,
        )
    }
}
pub struct Batch {
    pub texture: String,
    pub vertices: Vec<crate::character::ParticleVertex>,
    pub blend: Blend,
}
pub fn sample(character: &Character, fit: Fit, seconds: f32) -> Vec<Batch> {
    let mut batches = Vec::new();
    // Establish body/weapon depth before the attached, non-depth-writing glow layers.
    for effects in [false, true] {
        for part in character
            .parts
            .iter()
            .filter(|p| p.effect.is_some() == effects)
        {
            let opacity = part.opacity(seconds);
            if opacity <= 0.0 {
                continue;
            }
            let vertices = character.portrait_vertices(part, seconds);
            batches.push(Batch {
                texture: part.texture.clone(),
                vertices: part
                    .mesh
                    .opaque_indices
                    .iter()
                    .chain(&part.mesh.alpha_indices)
                    .map(|i| {
                        let (p, uv) = vertices[*i as usize];
                        fit.vertex(p, uv, opacity)
                    })
                    .collect(),
                blend: part.effect.as_ref().map_or(Blend::Alpha, |e| e.blend),
            });
        }
    }
    for effect in &character.particles {
        batches.push(Batch {
            texture: effect.texture.clone(),
            vertices: character
                .portrait_particles(effect, seconds)
                .into_iter()
                .map(|(p, uv, opacity)| fit.vertex(p, uv, opacity))
                .collect(),
            blend: effect.timing.blend,
        });
    }
    batches
}
// Software rendering is used only by explicit headless exports, never by redraws.
pub fn render(
    assets: &mut Assets,
    character: &Character,
    fit: Fit,
    seconds: f32,
) -> Result<RgbaImage> {
    render_batches(assets, sample(character, fit, seconds), SIZE)
}
pub fn render_batches(
    assets: &mut Assets,
    batches: Vec<Batch>,
    size: [u32; 2],
) -> Result<RgbaImage> {
    if size.contains(&0) || size.iter().any(|n| *n > 2048) {
        return Err("Invalid effect preview dimensions".into());
    }
    let mut image = RgbaImage::new(size[0], size[1]);
    let mut depth = vec![f32::INFINITY; (size[0] * size[1]) as usize];
    for batch in batches {
        let texture = assets.image(&batch.texture)?;
        for v in batch.vertices.chunks_exact(3) {
            raster(
                &mut image,
                &mut depth,
                &texture,
                [(v[0].0, v[0].1), (v[1].0, v[1].1), (v[2].0, v[2].1)],
                batch.blend,
                [v[0].2, v[1].2, v[2].2],
            );
        }
    }
    Ok(image)
}
pub fn check(character: &Character) -> Result<()> {
    let fit = Fit::new(character)?;
    let mut previous = None;
    let mut animated = false;
    for fraction in [0.0, 0.125, 0.25, 0.5, 0.75, 0.875] {
        let seconds = character.duration(Action::Idle).as_secs_f32() * fraction;
        let batches = sample(character, fit, seconds);
        let body: Vec<_> = batches
            .iter()
            .filter(|b| b.blend == Blend::Alpha)
            .flat_map(|b| b.vertices.iter().map(|v| v.0))
            .collect();
        if body.is_empty()
            || batches.iter().flat_map(|b| &b.vertices).any(|(p, uv, a)| {
                !p.iter()
                    .chain(uv)
                    .chain(std::iter::once(a))
                    .all(|v| v.is_finite())
            })
        {
            return Err("Invalid animated equipment portrait geometry".into());
        }
        animated |= previous.as_ref().is_some_and(|p| *p != body);
        previous = Some(body);
    }
    if !animated {
        return Err("Equipment portrait idle track is static".into());
    }
    Ok(())
}

pub fn export(
    assets: &mut Assets,
    character: &Character,
    directory: &std::path::Path,
) -> Result<()> {
    let fit = Fit::new(character)?;
    let mut strip = RgbaImage::new(SIZE[0] * 6, SIZE[1]);
    for i in 0..6 {
        let seconds = i as f32 * character.duration(Action::Idle).as_secs_f32() / 6.0;
        let image = render(assets, character, fit, seconds)?;
        image.save(directory.join(format!("equipment-preview-{i}.png")))?;
        image::imageops::overlay(&mut strip, &image, i64::from(i * SIZE[0]), 0);
    }
    strip.save(directory.join("equipment-preview-sequence.png"))?;
    check(character)
}
type Vertex = ([f32; 3], [f32; 2]);
/// Explicit software fixture for the world pose/effect path, without GPU/input.
pub fn export_cool(
    assets: &mut Assets,
    character: &Character,
    directory: &std::path::Path,
) -> Result<()> {
    if let Some(full) = &character.cool_full {
        let directory = directory.join("cool-full-set");
        std::fs::create_dir(&directory)?;
        let mut fixture = character.clone();
        fixture.cool = Some(full.clone());
        fixture.cool_full = None;
        export_cool(assets, &fixture, &directory)?;
    }
    let Some(effect) = &character.cool else {
        return Ok(());
    };
    let mut strip = RgbaImage::new(512 * 3, 512 * 3);
    for (i, seconds) in [
        0.,
        effect.delay + 0.1,
        effect.delay + 0.35,
        effect.delay + 0.6,
        effect.delay + 0.85,
        effect.delay + 1.1,
        effect.delay + 1.6,
        effect.delay + 2.6,
        effect.delay + effect.duration + 1.,
    ]
    .into_iter()
    .enumerate()
    {
        let social = Action::Social(sandbox_net::social::Social::Cool);
        let (action, progress) =
            social.presentation(seconds, character.duration(social).as_secs_f32());
        let burst = effect.sample(social, Some(seconds));
        let mut image = RgbaImage::from_pixel(512, 512, image::Rgba([24, 28, 32, 255]));
        let mut depth = vec![f32::INFINITY; 512 * 512];
        let convert = |p: [f32; 3]| [256. + p[0], 380. + p[1], p[2]];
        for (part, time) in character.parts.iter().map(|p| (p, seconds)).chain(
            burst
                .into_iter()
                .flat_map(|t| effect.parts.iter().map(move |p| (p, t))),
        ) {
            let opacity = part.opacity(time);
            if opacity <= 0. {
                continue;
            }
            let vertices = character.vertices(part, time, action, 0., progress);
            let texture = assets.image(&part.texture)?;
            for ids in part
                .mesh
                .opaque_indices
                .chunks_exact(3)
                .chain(part.mesh.alpha_indices.chunks_exact(3))
            {
                let v = ids
                    .iter()
                    .map(|i| vertices[*i as usize])
                    .collect::<Vec<_>>();
                raster(
                    &mut image,
                    &mut depth,
                    &texture,
                    [
                        (convert(v[0].0), v[0].1),
                        (convert(v[1].0), v[1].1),
                        (convert(v[2].0), v[2].1),
                    ],
                    part.effect.as_ref().map_or(Blend::Alpha, |e| e.blend),
                    [opacity; 3],
                );
            }
        }
        for (p, time) in character.particles.iter().map(|p| (p, seconds)).chain(
            burst
                .into_iter()
                .flat_map(|t| effect.particles.iter().map(move |p| (p, t))),
        ) {
            let texture = assets.image(&p.texture)?;
            for v in character
                .particle_vertices(p, time, action, 0., progress)
                .chunks_exact(3)
            {
                raster(
                    &mut image,
                    &mut depth,
                    &texture,
                    [
                        (convert(v[0].0), v[0].1),
                        (convert(v[1].0), v[1].1),
                        (convert(v[2].0), v[2].1),
                    ],
                    p.timing.blend,
                    [v[0].2, v[1].2, v[2].2],
                );
            }
        }
        image.save(directory.join(format!("cool-effect-{i}.png")))?;
        image::imageops::overlay(
            &mut strip,
            &image,
            ((i % 3) * 512) as i64,
            ((i / 3) * 512) as i64,
        );
    }
    strip.save(directory.join("cool-effect-sequence.png"))?;
    let layers: Vec<_> = effect.parts.iter().map(|p| {
        let samples = [0.,0.25,0.5,0.75,1.,1.5,2.,3.,4.].map(|time| {
            let v=character.vertices(p,time,Action::Social(sandbox_net::social::Social::Cool),0.,Some(1.));
            let min = [0,1,2].map(|axis|v.iter().map(|(p,_)|p[axis]).fold(f32::INFINITY,f32::min));
            let max = [0,1,2].map(|axis|v.iter().map(|(p,_)|p[axis]).fold(f32::NEG_INFINITY,f32::max));
            serde_json::json!({"time":time,"opacity":p.opacity(time),"min":min,"max":max})
        });
        serde_json::json!({"texture":p.texture,"mesh":p.mesh.name,"frames":p.local.as_ref().map(|m|m.frame_count),"bones":p.local.as_ref().map(|m|m.bone_count),"textureRows":p.mesh.texture_rows,"drawKeys":p.mesh.draw_keys,"alphaKeys":p.mesh.transparency_keys,"textureKeys":p.mesh.texture_keys,"bounds":[p.mesh.bounds_minimum,p.mesh.bounds_maximum],"samples":samples})
    }).collect();
    std::fs::write(
        directory.join("cool-layers.json"),
        serde_json::to_vec_pretty(&layers)?,
    )?;
    std::fs::write(
        directory.join("cool-effect.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"source":"original 3DEffect.ini / C3","effect":effect.name,"delaySeconds":effect.delay,"durationSeconds":effect.duration,"layers":effect.parts.iter().map(|p|serde_json::json!({"texture":p.texture,"vertexAlphaMin":p.mesh.vertices.iter().map(|v|v.colour>>24).min(),"vertexAlphaMax":p.mesh.vertices.iter().map(|v|v.colour>>24).max(),"rgb":p.mesh.vertices.iter().map(|v|v.colour&0xffffff).collect::<std::collections::BTreeSet<_>>()})).collect::<Vec<_>>(),"softwareFixture":true,"socketsOpened":false,"livePlayerChanged":false}),
        )?,
    )?;
    Ok(())
}
fn raster(
    image: &mut RgbaImage,
    depth: &mut [f32],
    texture: &RgbaImage,
    v: [Vertex; 3],
    blend: Blend,
    opacity: [f32; 3],
) {
    let edge = |a: [f32; 3], b: [f32; 3], p: [f32; 3]| {
        (p[0] - a[0]) * (b[1] - a[1]) - (p[1] - a[1]) * (b[0] - a[0])
    };
    let area = edge(v[0].0, v[1].0, v[2].0);
    if area.abs() < 0.001 || !area.is_finite() {
        return;
    }
    let min = [0, 1].map(|i| {
        v.iter()
            .map(|p| p.0[i])
            .fold(f32::INFINITY, f32::min)
            .floor()
            .max(0.0) as u32
    });
    let max = [0, 1].map(|i| {
        v.iter()
            .map(|p| p.0[i])
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil()
            .max(0.0)
            .min(if i == 0 {
                image.width()
            } else {
                image.height()
            } as f32) as u32
    });
    for y in min[1]..max[1] {
        for x in min[0]..max[0] {
            let p = [x as f32 + 0.5, y as f32 + 0.5, 0.0];
            let weights = [
                edge(v[1].0, v[2].0, p) / area,
                edge(v[2].0, v[0].0, p) / area,
                edge(v[0].0, v[1].0, p) / area,
            ];
            if weights.iter().any(|w| *w < 0.0) {
                continue;
            }
            let z = (0..3).map(|i| weights[i] * v[i].0[2]).sum::<f32>();
            let index = (y * image.width() + x) as usize;
            if z >= depth[index] {
                continue;
            }
            let uv = [0, 1].map(|a| {
                (0..3)
                    .map(|i| weights[i] * v[i].1[a])
                    .sum::<f32>()
                    .clamp(0.0, 1.0)
            });
            let mut tex = *texture.get_pixel(
                (uv[0] * (texture.width() - 1) as f32) as u32,
                (uv[1] * (texture.height() - 1) as f32) as u32,
            );
            tex[3] = (f32::from(tex[3])
                * (0..3)
                    .map(|i| weights[i] * opacity[i])
                    .sum::<f32>()
                    .clamp(0.0, 1.0)) as u8;
            if tex[3] < 8 {
                continue;
            }
            // Straight-alpha compositing preserves the native translucent hair edges.
            let target = image.get_pixel_mut(x, y);
            match blend {
                Blend::Alpha => {
                    image::Pixel::blend(target, &tex);
                    depth[index] = z;
                }
                _ => {
                    let old_alpha = f32::from(target[3]) / 255.0;
                    let mut light = [0.0_f32; 3];
                    for c in 0..3 {
                        let factor = if blend == Blend::ColorAdditive {
                            tex[c]
                        } else {
                            tex[3]
                        };
                        light[c] = f32::from(tex[c]) * f32::from(factor) / 255.0;
                    }
                    // PNGs cannot encode additive blending. Preserve coverage
                    // from emitted color, never opaque black particle canvases.
                    let alpha = old_alpha.max(light.iter().copied().fold(0.0, f32::max) / 255.0);
                    if alpha > 0.0 {
                        for c in 0..3 {
                            target[c] = ((f32::from(target[c]) * old_alpha + light[c]) / alpha)
                                .min(255.0) as u8;
                        }
                        target[3] = (alpha * 255.0).round() as u8;
                    }
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;
    #[test]
    fn fit_uses_one_camera_and_rejects_invalid_bounds() {
        let fit = Fit::from_bounds([-20.0, -200.0, 120.0, 10.0]).unwrap();
        for p in [[-20.0, -200.0, 1.0], [120.0, 10.0, 1.0]] {
            let (q, _, _) = fit.vertex(p, [0.0; 2], 1.0);
            assert!(q[0] >= 3.9 && q[0] <= SIZE[0] as f32 - 3.9);
            assert!(q[1] >= 3.9 && q[1] <= SIZE[1] as f32 - 3.9);
        }
        assert!(Fit::from_bounds([f32::NAN, 0.0, 1.0, 1.0]).is_err());
        assert!(Fit::from_bounds([2.0, 0.0, 1.0, 1.0]).is_err());
    }
    #[test]
    fn additive_effects_respect_actor_depth_without_writing_it() {
        let mut image = RgbaImage::new(4, 4);
        let mut depth = vec![1.0; 16];
        let tex = RgbaImage::from_pixel(1, 1, Rgba([100, 0, 0, 255]));
        let v = [
            ([0.0, 0.0, 0.5], [0.0; 2]),
            ([4.0, 0.0, 0.5], [0.0; 2]),
            ([0.0, 4.0, 0.5], [0.0; 2]),
        ];
        raster(&mut image, &mut depth, &tex, v, Blend::Additive, [0.5; 3]);
        assert_eq!(depth[0], 1.0);
        let pixel = image.get_pixel(0, 0);
        assert!((49..=50).contains(&(u16::from(pixel[0]) * u16::from(pixel[3]) / 255)));
        let before = image.clone();
        raster(
            &mut image,
            &mut depth,
            &tex,
            v.map(|(mut p, uv)| {
                p[2] = 2.0;
                (p, uv)
            }),
            Blend::Additive,
            [1.0; 3],
        );
        assert_eq!(image, before);
        let black = RgbaImage::from_pixel(1, 1, Rgba([0, 0, 0, 255]));
        let mut clear = RgbaImage::new(4, 4);
        raster(&mut clear, &mut depth, &black, v, Blend::Additive, [1.0; 3]);
        assert_eq!(clear.get_pixel(0, 0)[3], 0);
    }
    #[test]
    fn portrait_depth_and_alpha_keep_the_front_surface() {
        let mut image = RgbaImage::new(4, 4);
        let mut depth = vec![f32::INFINITY; 16];
        let red = RgbaImage::from_pixel(1, 1, Rgba([255, 0, 0, 255]));
        let v = [
            ([0.0, 0.0, 1.0], [0.0; 2]),
            ([4.0, 0.0, 1.0], [0.0; 2]),
            ([0.0, 4.0, 1.0], [0.0; 2]),
        ];
        raster(&mut image, &mut depth, &red, v, Blend::Alpha, [1.0; 3]);
        let blue = RgbaImage::from_pixel(1, 1, Rgba([0, 0, 255, 255]));
        raster(
            &mut image,
            &mut depth,
            &blue,
            v.map(|(mut p, uv)| {
                p[2] = 2.0;
                (p, uv)
            }),
            Blend::Alpha,
            [1.0; 3],
        );
        assert_eq!(*image.get_pixel(0, 0), Rgba([255, 0, 0, 255]));
    }
}
