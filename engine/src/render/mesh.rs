use std::collections::HashMap;

use wgpu::util::DeviceExt;

use super::mesh_lod;

/// One vertex of a coloured, flat-shaded mesh: the baked model-pack vertex (terrain uses it too).
/// Colour is sRGB bytes, as authored; the shader converts it to linear. `bone` is for rigid skinning.
pub use pack::PackVertex as ColorVertex;

/// GPU layout of ColorVertex (32 bytes: position, normal, sRGB colour, bone + padding).
pub const COLOR_VERTEX_LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
    array_stride: std::mem::size_of::<ColorVertex>() as u64,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Unorm8x4, 3 => Uint8x4],
};

/// A mesh living on the GPU, drawn through an index buffer. The vertices are de-duplicated on
/// position, colour and bone (the shader computes the flat face normal itself), so `vertex_count`
/// is the number of unique vertices and `index_count` the number of indices (3 per triangle).
pub struct GpuMesh {
    pub vertices: wgpu::Buffer,
    pub vertex_count: u32,
    pub indices: wgpu::Buffer,
    /// Indices of level 0 (the full mesh). See `lods` for the far levels.
    pub index_count: u32,
    /// `(start, count)` in `indices` of each level: level 0 is the full mesh, levels 1 and 2 are
    /// far versions (see `mesh_lod.rs`). Always at least one entry.
    pub lods: Vec<(u32, u32)>,
    pub index_format: wgpu::IndexFormat,
    /// World-space bounds, for culling.
    pub min: glam::Vec3,
    pub max: glam::Vec3,
}

/// Merges vertices that share position (exact bits), colour and bone. Returns the unique vertices
/// (first occurrence kept, so the normal of the first triangle is used) and one index per input
/// vertex, in the same order, so triangle order and winding are preserved.
pub fn index_vertices(src: &[ColorVertex]) -> (Vec<ColorVertex>, Vec<u32>) {
    let mut seen: HashMap<([u32; 3], [u8; 4], u8), u32> = HashMap::new();
    let mut unique: Vec<ColorVertex> = Vec::new();
    let mut indices = Vec::with_capacity(src.len());
    for v in src {
        let key = (v.position.map(f32::to_bits), v.color, v.bone);
        let index = *seen.entry(key).or_insert_with(|| {
            unique.push(*v);
            (unique.len() - 1) as u32
        });
        indices.push(index);
    }
    (unique, indices)
}

impl GpuMesh {
    /// The index range to draw for a level. A level the mesh does not have uses its farthest one.
    pub fn lod_range(&self, lod: u8) -> std::ops::Range<u32> {
        let (start, count) = self.lods[(lod as usize).min(self.lods.len() - 1)];
        start..start + count
    }

    /// A mesh with only its full level (triangles reordered for the vertex cache). Ground, props and
    /// effects use this: they never draw the automatic far levels, so building them would waste load time.
    pub fn new(device: &wgpu::Device, label: &str, vertices: &[ColorVertex]) -> Self {
        Self::build(device, label, vertices, Build::Cached)
    }

    /// A mesh built as fast as possible (plain 0..n indices, no merging or reordering), for big meshes
    /// remade during play (the far skyline): building one costs ~2x less CPU than `new`.
    pub fn new_quick(device: &wgpu::Device, label: &str, vertices: &[ColorVertex]) -> Self {
        Self::build(device, label, vertices, Build::Quick)
    }

    /// A mesh with automatic far levels (`data/mesh_lod.json`), for characters drawn by distance.
    pub fn new_with_lods(device: &wgpu::Device, label: &str, vertices: &[ColorVertex]) -> Self {
        Self::build(device, label, vertices, Build::Lods)
    }

    /// Like `new_with_lods` for props: the far levels may also drop tiny loose parts (v3.2).
    pub fn new_prop(device: &wgpu::Device, label: &str, vertices: &[ColorVertex]) -> Self {
        Self::build(device, label, vertices, Build::PropLods)
    }

    fn build(device: &wgpu::Device, label: &str, vertices: &[ColorVertex], how: Build) -> Self {
        crate::timing::count_new_mesh();
        let mut min = glam::Vec3::splat(f32::MAX);
        let mut max = glam::Vec3::splat(f32::MIN);
        for v in vertices {
            let p = glam::Vec3::from(v.position);
            min = min.min(p);
            max = max.max(p);
        }
        let (unique, levels) = match how {
            Build::Quick => (vertices.to_vec(), vec![(0..vertices.len() as u32).collect()]),
            Build::Cached => {
                let (unique, indices) = index_vertices(vertices);
                let order = mesh_lod::cache_order(&unique, &indices);
                (unique, vec![order])
            }
            Build::Lods | Build::PropLods => {
                let (unique, indices) = index_vertices(vertices);
                let levels = mesh_lod::build_levels(&unique, &indices, mesh_lod::config(), matches!(how, Build::PropLods));
                (unique, levels)
            }
        };
        let (all_indices, lods) = mesh_lod::pack_levels(&levels);
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: bytemuck::cast_slice(&unique),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let (index_format, index_bytes): (wgpu::IndexFormat, Vec<u8>) = if unique.len() <= 65535 {
            let small: Vec<u16> = all_indices.iter().map(|&i| i as u16).collect();
            (wgpu::IndexFormat::Uint16, bytemuck::cast_slice(&small).to_vec())
        } else {
            (wgpu::IndexFormat::Uint32, bytemuck::cast_slice(&all_indices).to_vec())
        };
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: &index_bytes,
            usage: wgpu::BufferUsages::INDEX,
        });
        Self {
            vertices: vertex_buffer,
            vertex_count: unique.len() as u32,
            indices: index_buffer,
            index_count: levels[0].len() as u32,
            lods,
            index_format,
            min,
            max,
        }
    }
}

/// How much work `GpuMesh::build` does on the triangles.
#[derive(Clone, Copy)]
enum Build {
    Quick,
    Cached,
    Lods,
    PropLods,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(position: [f32; 3], color: [u8; 4], bone: u8, normal: [f32; 3]) -> ColorVertex {
        ColorVertex { position, normal, color, bone, _pad: [0; 3] }
    }

    const RED: [u8; 4] = [200, 30, 30, 255];
    const GREEN: [u8; 4] = [30, 200, 30, 255];
    const UP: [f32; 3] = [0.0, 1.0, 0.0];

    #[test]
    fn two_triangles_sharing_an_edge_become_four_vertices() {
        // Square split along the diagonal (0,0)-(1,1): the two shared corners are the same point.
        let a = v([0.0, 0.0, 0.0], RED, 0, UP);
        let b = v([1.0, 0.0, 0.0], RED, 0, UP);
        let c = v([1.0, 0.0, 1.0], RED, 0, UP);
        let d = v([0.0, 0.0, 1.0], RED, 0, UP);
        let src = [a, b, c, a, c, d];
        let (unique, indices) = index_vertices(&src);
        assert_eq!(unique.len(), 4);
        assert_eq!(indices.len(), 6);
        assert_eq!(indices, vec![0, 1, 2, 0, 2, 3]);
    }

    #[test]
    fn different_colour_on_a_shared_corner_is_not_shared() {
        let a = v([0.0, 0.0, 0.0], RED, 0, UP);
        let b = v([1.0, 0.0, 0.0], RED, 0, UP);
        let c = v([1.0, 0.0, 1.0], RED, 0, UP);
        let a2 = v([0.0, 0.0, 0.0], GREEN, 0, UP);
        let d = v([0.0, 0.0, 1.0], RED, 0, UP);
        let (unique, indices) = index_vertices(&[a, b, c, a2, c, d]);
        assert_eq!(unique.len(), 5);
        assert_eq!(indices, vec![0, 1, 2, 3, 2, 4]);
    }

    #[test]
    fn different_bone_is_not_shared() {
        let a = v([0.0; 3], RED, 0, UP);
        let b = v([0.0; 3], RED, 1, UP);
        let (unique, indices) = index_vertices(&[a, b, a]);
        assert_eq!(unique.len(), 2);
        assert_eq!(indices, vec![0, 1, 0]);
    }

    #[test]
    fn normals_are_ignored_when_merging() {
        // Same corner, different (flat) face normals: merged, the first normal is kept.
        let a = v([0.0; 3], RED, 0, [0.0, 1.0, 0.0]);
        let b = v([0.0; 3], RED, 0, [1.0, 0.0, 0.0]);
        let (unique, indices) = index_vertices(&[a, b]);
        assert_eq!(unique.len(), 1);
        assert_eq!(indices, vec![0, 0]);
        assert_eq!(unique[0].normal, [0.0, 1.0, 0.0]);
    }

    #[test]
    fn triangle_winding_is_preserved() {
        let p = [v([0.0; 3], RED, 0, UP), v([1.0, 0.0, 0.0], RED, 0, UP), v([0.0, 0.0, 1.0], RED, 0, UP)];
        let (unique, indices) = index_vertices(&[p[0], p[2], p[1]]);
        assert_eq!(indices, vec![0, 1, 2]);
        assert_eq!(unique[1].position, [0.0, 0.0, 1.0]);
        assert_eq!(unique[2].position, [1.0, 0.0, 0.0]);
    }
}
