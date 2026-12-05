//! Native SHAP ribbon endpoints and SMOT frame matrices (C3_CORE Shape_Load).
use super::*;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct C3Shape {
    pub name: String,
    pub polygons: Vec<Vec<Vector3>>,
    pub texture: String,
    pub segments: u32,
    pub matrices: Vec<Matrix4>,
}

impl C3Shape {
    pub(super) fn parse(bytes: &[u8]) -> Result<Self, ContentError> {
        let mut r = SliceReader::new("C3 SHAP", bytes);
        let name = read_sized_string(&mut r)?;
        let count = r.read_u32_le()?;
        if count == 0 || count > 256 {
            return Err(invalid("Invalid shape polygon count"));
        }
        let mut polygons = Vec::new();
        for _ in 0..count {
            let n = r.read_u32_le()?;
            if !(2..=256).contains(&n) {
                return Err(invalid("Invalid shape point count"));
            }
            let points = (0..n)
                .map(|_| read_vector3(&mut r))
                .collect::<Result<Vec<_>, _>>()?;
            if points
                .iter()
                .any(|p| ![p.x, p.y, p.z].iter().all(|n| n.is_finite()))
            {
                return Err(invalid("Nonfinite shape point"));
            }
            polygons.push(points);
        }
        let texture = read_sized_string(&mut r)?;
        let segments = r.read_u32_le()?;
        if !(1..=256).contains(&segments) || r.remaining() != 0 {
            return Err(invalid("Unsupported shape segment count/trailer"));
        }
        Ok(Self {
            name,
            polygons,
            texture,
            segments,
            matrices: Vec::new(),
        })
    }
    pub(super) fn motion(&mut self, bytes: &[u8]) -> Result<(), ContentError> {
        let mut r = SliceReader::new("C3 SMOT", bytes);
        let frames = r.read_u32_le()?;
        if frames == 0
            || frames > 4096
            || frames as usize * 64 != r.remaining()
            || u64::from(frames) * u64::from(self.segments + 1) > 262144
        {
            return Err(invalid("Invalid shape motion size"));
        }
        self.matrices = (0..frames)
            .map(|_| read_matrix(&mut r))
            .collect::<Result<Vec<_>, _>>()?;
        if self
            .matrices
            .iter()
            .flat_map(|m| m.values)
            .any(|n| !n.is_finite())
        {
            return Err(invalid("Nonfinite shape motion"));
        }
        Ok(())
    }
    /// Reconstruct elapsed authored endpoint history, independent of redraw rate.
    pub fn ribbon(&self) -> Result<(C3Mesh, C3Motion), ContentError> {
        if self.matrices.is_empty() {
            return Err(invalid("Shape has no SMOT"));
        }
        let edges = self.segments + 1;
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        for edge in 0..edges {
            for side in 0..2 {
                vertices.push(C3Vertex {
                    position: self.polygons[0][side],
                    texture_coordinate: Vector2 {
                        x: 0.95 * (1. - edge as f32 / self.segments as f32),
                        y: side as f32,
                    },
                    colour: u32::MAX,
                    bone_indices: [edge, edge],
                    bone_weights: [1., 0.],
                });
            }
            if edge > 0 {
                let i = (edge * 2) as u16;
                indices.extend([i - 2, i - 1, i, i, i - 1, i + 1]);
            }
        }
        let keys = (0..self.matrices.len())
            .map(|frame| MotionKey {
                frame: frame as u32,
                bone_matrices: (0..edges as usize)
                    .map(|age| self.matrices[frame.saturating_sub(age)])
                    .collect(),
            })
            .collect();
        let mesh = C3Mesh {
            name: self.name.clone(),
            blend_count: 1,
            opaque_vertex_count: 0,
            alpha_vertex_count: vertices.len() as u32,
            vertices,
            opaque_indices: Vec::new(),
            alpha_indices: indices,
            texture_name: self.texture.clone(),
            bounds_minimum: Vector3::default(),
            bounds_maximum: Vector3::default(),
            initial_matrix: Matrix4::IDENTITY,
            texture_rows: 1,
            transparency_keys: Vec::new(),
            draw_keys: Vec::new(),
            texture_keys: Vec::new(),
            extension_tag: None,
        };
        Ok((
            mesh,
            C3Motion {
                bone_count: edges,
                frame_count: self.matrices.len() as u32,
                keys,
                morph_count: 0,
                morph_values: Vec::new(),
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_shape_and_motion_build_finite_elapsed_history_without_wrapping() {
        let mut bytes = Vec::new();
        bytes.extend(1u32.to_le_bytes());
        bytes.push(b't');
        bytes.extend(1u32.to_le_bytes());
        bytes.extend(2u32.to_le_bytes());
        for value in [0f32, 0., 0., 0., 1., 0.] {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(0u32.to_le_bytes());
        bytes.extend(2u32.to_le_bytes());
        let mut shape = C3Shape::parse(&bytes).unwrap();
        for n in 0..bytes.len() {
            assert!(C3Shape::parse(&bytes[..n]).is_err());
        }
        let mut motion = 2u32.to_le_bytes().to_vec();
        let mut translated = Matrix4::IDENTITY;
        translated.values[12] = 10.;
        for matrix in [Matrix4::IDENTITY, translated] {
            for value in matrix.values {
                motion.extend(value.to_le_bytes());
            }
        }
        shape.motion(&motion).unwrap();
        let (mesh, clip) = shape.ribbon().unwrap();
        assert_eq!((mesh.vertices.len(), mesh.alpha_indices.len()), (6, 12));
        assert_eq!(
            clip.matrix_at(0, 1.).transform_point(Vector3::default()).x,
            10.
        );
        assert_eq!(
            clip.matrix_at(2, 1.).transform_point(Vector3::default()).x,
            0.
        );
        assert!(shape.motion(&motion[..motion.len() - 1]).is_err());
    }
}
