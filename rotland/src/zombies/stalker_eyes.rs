//! The night stalker's glowing eyes: two small self-lit fans on the head bone (R61-06).
//!
//! The look itself is `assets/models/characters/zombie_stalker.glb` (built by
//! `tools/blender/characters/stalker_details.py`). Blender cannot set vertex alpha, so the eyes are
//! a separate mesh built here: vertex alpha 0 = self-lit, the same trick as `floodlight_glow.rs`.
//! No light source is added. `zombies/rendering.rs` draws it with the stalker's own skin matrices.

use std::f32::consts::TAU;

use engine::render::GpuMesh;
use pack::PackVertex;

/// Eye centres in glTF model space (Y up, metres, facing -Z), printed by `stalker_details.py`.
// new: DECISIONS 2026-12-05 (eye spots printed by stalker_details.py)
pub const EYE_SPOTS: [[f32; 3]; 2] = [[0.0252, 1.8648, -0.0960], [-0.0252, 1.8648, -0.0960]];
// new: DECISIONS 2026-12-05 (eye glow size, lead default; check in the picture)
pub const EYE_RADIUS: f32 = 0.035;
// new: DECISIONS 2026-12-05 (red eyes, owner: glowing eyes give it away)
pub const GLOW_COLOR: [u8; 4] = [255, 40, 40, 0];
/// The look whose head gets the eyes (the `zombie_stalker` model in the pack).
pub(super) const STALKER_LOOK: &str = "zombie_stalker";
/// Fan segments per eye: a cheap round shape.
// new: DECISIONS 2026-12-05 (eye fan segments: an octagon, as the lens glow)
const SEGMENTS: usize = 8;

/// The two eye fans as vertices on `head_bone` (rest pose, model space).
/// Each fan is one triangle per segment, wound so the normal points forward (-Z).
pub fn eye_glow_vertices(head_bone: u8) -> Vec<PackVertex> {
    let normal = [0.0, 0.0, -1.0];
    let mut out = Vec::with_capacity(EYE_SPOTS.len() * SEGMENTS * 3);
    for c in EYE_SPOTS {
        let ring: Vec<[f32; 3]> = (0..SEGMENTS)
            .map(|i| {
                let a = i as f32 / SEGMENTS as f32 * TAU;
                [c[0] + EYE_RADIUS * a.cos(), c[1] + EYE_RADIUS * a.sin(), c[2]]
            })
            .collect();
        for i in 0..SEGMENTS {
            // Centre, then the ring in reverse order: the normal then points to -Z.
            let corners = [c, ring[(i + 1) % SEGMENTS], ring[i]];
            for position in corners {
                out.push(PackVertex { position, normal, color: GLOW_COLOR, bone: head_bone, _pad: [0; 3] });
            }
        }
    }
    out
}

/// Triangles in the eye mesh (for the test).
#[cfg(test)]
fn eye_glow_triangle_count() -> usize {
    eye_glow_vertices(0).len() / 3
}

/// Uploads the eye fans on `head_bone` (the stalker look's head joint index).
pub(super) fn eye_glow_mesh(device: &wgpu::Device, head_bone: u8) -> GpuMesh {
    GpuMesh::new(device, "stalker eyes", &eye_glow_vertices(head_bone))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The look file, relative to the repo root.
    const STALKER_GLB: &str = "assets/models/characters/zombie_stalker.glb";
    const HEAD_BONE: u8 = 5; // index of "head" in BONE_NAMES (tools/blender/characters/humanoid.py)

    fn glb_bytes() -> Vec<u8> {
        std::fs::read(paths::repo_path(STALKER_GLB)).expect("zombie_stalker.glb is in the repo")
    }

    #[test]
    fn stalker_model_glb_exists_and_is_gltf() {
        let bytes = glb_bytes();
        assert_eq!(&bytes[..4], b"glTF", "binary glTF magic");
        assert!(bytes.len() < 8 * 1024 * 1024, "look file stays small: {} bytes", bytes.len());
    }

    #[test]
    fn stalker_model_glb_has_the_look_name() {
        let bytes = glb_bytes();
        // GLB: 12-byte header, then the JSON chunk: u32 length, u32 type ("JSON"), then the text.
        let len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        assert_eq!(&bytes[16..20], b"JSON", "first chunk is JSON");
        let json = String::from_utf8_lossy(&bytes[20..20 + len]);
        assert!(json.contains("\"zombie_stalker\""), "JSON names the look");
    }

    #[test]
    fn stalker_model_eye_vertices_are_self_lit() {
        for v in eye_glow_vertices(HEAD_BONE) {
            assert_eq!(v.color[3], 0, "alpha 0 means self-lit");
        }
    }

    #[test]
    fn stalker_model_eye_vertices_follow_the_head_bone() {
        for v in eye_glow_vertices(HEAD_BONE) {
            assert_eq!(v.bone, HEAD_BONE);
        }
    }

    #[test]
    fn stalker_model_eye_spots_are_two_and_above_the_hips() {
        assert_eq!(EYE_SPOTS.len(), 2);
        for spot in EYE_SPOTS {
            assert!(spot[1] > 1.0, "eye above the hips: y = {}", spot[1]);
        }
        assert!(EYE_SPOTS[0][0] * EYE_SPOTS[1][0] < 0.0, "one eye on each side");
    }

    #[test]
    fn stalker_model_eye_mesh_has_two_fans() {
        assert_eq!(eye_glow_vertices(HEAD_BONE).len(), 2 * 8 * 3);
        assert_eq!(eye_glow_triangle_count(), 2 * 8);
    }

    #[test]
    fn stalker_model_eye_fans_face_forward() {
        for v in eye_glow_vertices(HEAD_BONE) {
            assert_eq!(v.normal, [0.0, 0.0, -1.0], "normal points forward (-Z)");
        }
    }
}
