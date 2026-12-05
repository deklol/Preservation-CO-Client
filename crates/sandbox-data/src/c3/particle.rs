//! Recorded PTCL frames used by the supplied legacy weapon effects.
use super::{Matrix4, Vector3, invalid, read_matrix, read_sized_string, read_vector3};
use crate::{ContentError, SliceReader};
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct C3Particle {
    pub position: Vector3,
    pub age: f32,
    pub size: f32,
}
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct C3ParticleFrame {
    pub particles: Vec<C3Particle>,
    pub matrix: Matrix4,
}
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct C3ParticleSystem {
    pub name: String,
    pub texture_name: String,
    pub rows: u32,
    pub frames: Vec<C3ParticleFrame>,
}
impl C3ParticleSystem {
    pub(super) fn parse(bytes: &[u8]) -> Result<Self, ContentError> {
        let mut r = SliceReader::new("C3 PTCL", bytes);
        let name = read_sized_string(&mut r)?;
        let texture_name = read_sized_string(&mut r)?;
        let rows = r.read_u32_le()?;
        let maximum = r.read_u32_le()?;
        let count = r.read_u32_le()?;
        if !(1..=256).contains(&rows)
            || maximum > 4096
            || count == 0
            || count > 10000
            || count as usize > r.remaining() / 4
        {
            return Err(invalid("PTCL counts exceed bounds"));
        }
        let mut total = 0usize;
        let mut frames = Vec::new();
        for _ in 0..count {
            let n = r.read_u32_le()? as usize;
            total += n;
            if n > maximum as usize || total > 1_000_000 || (n > 0 && n * 20 + 64 > r.remaining()) {
                return Err(invalid("PTCL frame exceeds bounds"));
            }
            let mut particles = Vec::with_capacity(n);
            for _ in 0..n {
                particles.push(C3Particle {
                    position: read_vector3(&mut r)?,
                    age: 0.0,
                    size: 0.0,
                });
            }
            for p in &mut particles {
                p.age = r.read_f32_le()?;
            }
            for p in &mut particles {
                p.size = r.read_f32_le()?;
            }
            let matrix = if n > 0 {
                read_matrix(&mut r)?
            } else {
                Matrix4::IDENTITY
            };
            if particles.iter().any(|p| {
                ![p.position.x, p.position.y, p.position.z, p.age, p.size]
                    .iter()
                    .all(|x| x.is_finite())
                    || !(0.0..=1.001).contains(&p.age)
                    || !(0.0..=10000.0).contains(&p.size)
            }) || matrix.values.iter().any(|v| !v.is_finite())
            {
                return Err(invalid("Invalid PTCL particle values"));
            }
            frames.push(C3ParticleFrame { particles, matrix });
        }
        if r.remaining() != 0 {
            return Err(invalid("Unparsed PTCL data"));
        }
        Ok(Self {
            name,
            texture_name,
            rows,
            frames,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Vec<u8> {
        let mut b = Vec::new();
        for name in [b"test".as_slice(), b"1.tga".as_slice()] {
            b.extend_from_slice(&(name.len() as u32).to_le_bytes());
            b.extend_from_slice(name);
        }
        for n in [4u32, 1, 2, 1] {
            b.extend_from_slice(&n.to_le_bytes());
        }
        for f in [1.0f32, 2.0, 3.0, 0.5, 4.0] {
            b.extend_from_slice(&f.to_le_bytes());
        }
        for f in Matrix4::IDENTITY.values {
            b.extend_from_slice(&f.to_le_bytes());
        }
        b.extend_from_slice(&0u32.to_le_bytes());
        b
    }
    #[test]
    fn particle_arrays_and_empty_frame_have_distinct_layouts() {
        let s = C3ParticleSystem::parse(&sample()).unwrap();
        assert_eq!(s.frames[0].particles[0].size, 4.0);
        assert_eq!(s.frames[0].particles[0].position.y, 2.0);
        assert!(s.frames[1].particles.is_empty());
    }
    #[test]
    fn every_truncated_prefix_and_oversized_frame_is_rejected() {
        let mut b = sample();
        for n in 0..b.len() {
            assert!(C3ParticleSystem::parse(&b[..n]).is_err());
        }
        b[29..33].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(C3ParticleSystem::parse(&b).is_err());
    }
}
