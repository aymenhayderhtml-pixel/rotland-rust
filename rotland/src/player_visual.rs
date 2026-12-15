//! Player visual representation: rigged body mesh, humanoid animation state,
//! and static weapon model attached to the right hand.

use engine::anim::Rig;
use engine::render::{GpuMesh, SkinInstance, SkinnedBatch};
use glam::{Mat4, Vec3};
use humanoid::{weapon_world_matrix, weapon_world_matrix_named, HumanoidAnimator, Locomotion};
use pack::{Joint, ModelPack, PackVertex, Skeleton};

/// Pure helper: returns the requested model from `pack`, or falls back to `fallback_name` if missing.
/// Logs an error message if the primary model is missing.
#[cfg(test)]
pub fn pick_model_or_fallback<'a>(
    pack: &'a ModelPack,
    name: &str,
    fallback_name: Option<&str>,
) -> Option<&'a pack::Model> {
    if let Some(m) = pack.find(name) {
        return Some(m);
    }
    eprintln!("player_visual: model '{name}' not found in pack");
    if let Some(fb) = fallback_name
        && let Some(m) = pack.find(fb) {
            eprintln!("player_visual: using fallback model '{fb}' for '{name}'");
            return Some(m);
        }
    None
}

/// Creates a minimal fallback skeleton with a root joint and hand_R attachment joint.
pub fn fallback_skeleton() -> Skeleton {
    let make_joint = |name: &str, parent: Option<u16>| Joint {
        name: name.to_string(),
        parent,
        inverse_bind: Mat4::IDENTITY.to_cols_array(),
        rest_translation: [0.0, 0.0, 0.0],
        rest_rotation: [0.0, 0.0, 0.0, 1.0],
        rest_scale: [1.0, 1.0, 1.0],
    };
    Skeleton {
        joints: vec![
            make_joint("root", None),
            make_joint("hand_R", Some(0)),
        ],
    }
}

/// Generates a simple box mesh (12 triangles / 36 vertices) as a fallback when character geometry is missing.
pub fn fallback_box_vertices() -> Vec<PackVertex> {
    let min = [-0.25f32, 0.0, -0.25];
    let max = [0.25f32, 1.8, 0.25];
    let color = [180, 180, 180, 255];
    let mut v = Vec::with_capacity(36);

    let mut add_quad = |p1: [f32; 3], p2: [f32; 3], p3: [f32; 3], p4: [f32; 3], n: [f32; 3]| {
        v.push(PackVertex { position: p1, normal: n, color, bone: 0, _pad: [0; 3] });
        v.push(PackVertex { position: p2, normal: n, color, bone: 0, _pad: [0; 3] });
        v.push(PackVertex { position: p3, normal: n, color, bone: 0, _pad: [0; 3] });

        v.push(PackVertex { position: p1, normal: n, color, bone: 0, _pad: [0; 3] });
        v.push(PackVertex { position: p3, normal: n, color, bone: 0, _pad: [0; 3] });
        v.push(PackVertex { position: p4, normal: n, color, bone: 0, _pad: [0; 3] });
    };

    // Front (+Z)
    add_quad([min[0], min[1], max[2]], [max[0], min[1], max[2]], [max[0], max[1], max[2]], [min[0], max[1], max[2]], [0.0, 0.0, 1.0]);
    // Back (-Z)
    add_quad([max[0], min[1], min[2]], [min[0], min[1], min[2]], [min[0], max[1], min[2]], [max[0], max[1], min[2]], [0.0, 0.0, -1.0]);
    // Left (-X)
    add_quad([min[0], min[1], min[2]], [min[0], min[1], max[2]], [min[0], max[1], max[2]], [min[0], max[1], min[2]], [-1.0, 0.0, 0.0]);
    // Right (+X)
    add_quad([max[0], min[1], max[2]], [max[0], min[1], min[2]], [max[0], max[1], min[2]], [max[0], max[1], max[2]], [1.0, 0.0, 0.0]);
    // Top (+Y)
    add_quad([min[0], max[1], max[2]], [max[0], max[1], max[2]], [max[0], max[1], min[2]], [min[0], max[1], min[2]], [0.0, 1.0, 0.0]);
    // Bottom (-Y)
    add_quad([min[0], min[1], min[2]], [max[0], min[1], min[2]], [max[0], min[1], max[2]], [min[0], min[1], max[2]], [0.0, -1.0, 0.0]);

    v
}

/// Posed humanoid character mesh with optional weapon attachment.
pub struct PlayerVisual {
    body_mesh: GpuMesh,
    rig: Rig,
    pub animator: HumanoidAnimator,
    weapon_mesh: Option<GpuMesh>,
    weapon_name: Option<String>,
    shield_mesh: Option<GpuMesh>,
    shield_name: Option<String>,
    hand_joint: usize,
    left_arm_joint: Option<usize>,
    chest_joint: Option<usize>,
}

impl PlayerVisual {
    /// Loads a rigged humanoid character model and optional weapon from `pack`.
    /// Missing models or skeletons log an error and use a fallback (box mesh / skip weapon).
    pub fn load(
        device: &wgpu::Device,
        pack: &ModelPack,
        char_name: &str,
        weapon_model: Option<&str>,
    ) -> Self {
        let (body_mesh, rig, mut animator) = match pack.find(char_name) {
            Some(char_model) => match &char_model.skeleton {
                Some(skeleton) => {
                    let rig = Rig::new(skeleton);
                    let body_mesh = GpuMesh::new(device, char_name, &char_model.vertices);
                    let animator = HumanoidAnimator::new(skeleton, &char_model.clips);
                    (body_mesh, rig, animator)
                }
                None => {
                    eprintln!("player_visual: character model '{char_name}' has no skeleton; using fallback box mesh");
                    let skel = fallback_skeleton();
                    let rig = Rig::new(&skel);
                    let animator = HumanoidAnimator::new(&skel, &[]);
                    let box_verts = fallback_box_vertices();
                    let body_mesh = GpuMesh::new(device, "fallback_box", &box_verts);
                    (body_mesh, rig, animator)
                }
            },
            None => {
                eprintln!("player_visual: character model '{char_name}' not found in pack; using fallback box mesh");
                let skel = fallback_skeleton();
                let rig = Rig::new(&skel);
                let animator = HumanoidAnimator::new(&skel, &[]);
                let box_verts = fallback_box_vertices();
                let body_mesh = GpuMesh::new(device, "fallback_box", &box_verts);
                (body_mesh, rig, animator)
            }
        };

        let hand_joint = rig.joint_index("hand_R").unwrap_or(0);
        let left_arm_joint = rig.joint_index("forearm_L").or_else(|| rig.joint_index("hand_L"));
        let chest_joint = rig.joint_index("chest");

        let (weapon_mesh, weapon_name) = match weapon_model {
            Some(wname) => match pack.find(wname) {
                Some(wmodel) => (
                    Some(GpuMesh::new(device, wname, &wmodel.vertices)),
                    Some(wname.to_string()),
                ),
                None => {
                    eprintln!("player_visual: weapon model '{wname}' not found in pack; skipping drawing weapon");
                    (None, None)
                }
            },
            None => (None, None),
        };
        // The first weapon needs its stance too; set_weapon returns early when the model is unchanged
        animator.set_weapon(weapon_name.as_deref());

        Self {
            body_mesh,
            rig,
            animator,
            weapon_mesh,
            weapon_name,
            shield_mesh: None,
            shield_name: None,
            hand_joint,
            left_arm_joint,
            chest_joint,
        }
    }

    /// Poses the character, writes skin matrices to `bones`, and returns the body and weapon batches.
    /// The weapon uses static instance bone_base 0 (identity matrix).
    pub fn pose(
        &mut self,
        dt: f32,
        pos: Vec3,
        yaw: f32,
        locomotion: Locomotion,
        bones: &mut Vec<Mat4>,
    ) -> (SkinnedBatch<'_>, Option<SkinnedBatch<'_>>) {
        let char_world = Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw);
        self.pose_world(dt, char_world, locomotion, bones, true)
    }

    /// Updates the animator and writes skin matrices without borrowing meshes.
    #[allow(dead_code)] // unused by humanoid_view/pose_check examples
    pub fn update_pose(
        &mut self,
        dt: f32,
        pos: Vec3,
        yaw: f32,
        locomotion: Locomotion,
        bones: &mut Vec<Mat4>,
    ) -> (usize, Option<Mat4>) {
        self.animator.update(dt, locomotion);
        let world = Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw);
        let base = bones.len();
        let joints = self.rig.joint_count();
        bones.resize(base + joints, Mat4::IDENTITY);
        self.animator.write_skin(&self.rig, &mut bones[base..]);
        let weapon_world = self.weapon_mesh.as_ref().map(|_| {
            let name = self.weapon_name.as_deref().unwrap_or("");
            if let Some(hold) = self.animator.weapon_hold() {
                weapon_world_matrix(
                    world,
                    &self.rig,
                    &bones[base..],
                    self.hand_joint,
                    hold.pos,
                    hold.rot_deg,
                )
            } else {
                weapon_world_matrix_named(
                    world,
                    &self.rig,
                    &bones[base..],
                    self.hand_joint,
                    name,
                )
            }
        });
        (base, weapon_world)
    }

    /// Builds body + weapon batches using an immutable `&self` borrow.
    #[allow(dead_code)] // unused by humanoid_view/pose_check examples
    pub fn build_pose(
        &self,
        pos: Vec3,
        yaw: f32,
        base: usize,
        weapon_world: Option<Mat4>,
    ) -> (SkinnedBatch<'_>, Option<SkinnedBatch<'_>>) {
        let world = Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw);
        let body_batch = SkinnedBatch {
            lod: 0,
            mesh: &self.body_mesh,
            instances: vec![SkinInstance::new(world, base as u32)],
        };

        let weapon_batch = self.weapon_mesh.as_ref().zip(weapon_world).map(|(wmesh, mat)| {
            SkinnedBatch {
                lod: 0,
                mesh: wmesh,
                instances: vec![SkinInstance::new(mat, 0)],
            }
        });

        (body_batch, weapon_batch)
    }

    /// Poses the character with an explicit world matrix; skips the weapon batch when `draw_weapon` is false.
    pub fn pose_world(
        &mut self,
        dt: f32,
        world: Mat4,
        locomotion: Locomotion,
        bones: &mut Vec<Mat4>,
        draw_weapon: bool,
    ) -> (SkinnedBatch<'_>, Option<SkinnedBatch<'_>>) {
        self.animator.update(dt, locomotion);

        let base = bones.len();
        let joints = self.rig.joint_count();
        bones.resize(base + joints, Mat4::IDENTITY);
        self.animator.write_skin(&self.rig, &mut bones[base..]);
        let weapon_hold = self.animator.weapon_hold();

        let body_batch = SkinnedBatch {
            lod: 0,
            mesh: &self.body_mesh,
            instances: vec![SkinInstance::new(world, base as u32)],
        };

        let weapon_batch = if draw_weapon {
            self.weapon_mesh.as_ref().map(|wmesh| {
                let name = self.weapon_name.as_deref().unwrap_or("");
                let weapon_world = if let Some(hold) = weapon_hold {
                    weapon_world_matrix(
                        world,
                        &self.rig,
                        &bones[base..],
                        self.hand_joint,
                        hold.pos,
                        hold.rot_deg,
                    )
                } else {
                    weapon_world_matrix_named(
                        world,
                        &self.rig,
                        &bones[base..],
                        self.hand_joint,
                        name,
                    )
                };
                SkinnedBatch {
                    lod: 0,
                    mesh: wmesh,
                    instances: vec![SkinInstance::new(weapon_world, 0)],
                }
            })
        } else {
            None
        };

        (body_batch, weapon_batch)
    }

    /// Probes ground surfaces under both feet and feeds them to the animator's foot IK.
    #[allow(dead_code)] // unused by the humanoid_view example, which includes this file
    pub fn update_foot_ground(
        &mut self,
        pos: Vec3,
        yaw: f32,
        ground: impl Fn(Vec3) -> Option<humanoid::foot_ik::GroundHit>,
    ) {
        const MAX_PROBE_DIST_SQ: f32 = 4.0; // new: DECISIONS 2026-11-23
        let char_world = Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw);
        let [left_probe, right_probe] = match self.animator.foot_ik_mut().probe_points() {
            Some([l, r]) => [
                if l.distance_squared(pos) > MAX_PROBE_DIST_SQ { pos } else { l },
                if r.distance_squared(pos) > MAX_PROBE_DIST_SQ { pos } else { r },
            ],
            None => [pos, pos],
        };
        let left = ground(left_probe);
        let right = ground(right_probe);
        self.animator.foot_ik_mut().set_ground(left, right, char_world);
    }

    /// Swaps the model held in the right hand (None: empty hand).
    #[allow(dead_code)] // unused by the humanoid_view example, which includes this file
    pub fn set_weapon(&mut self, device: &wgpu::Device, pack: &ModelPack, weapon_model: Option<&str>) {
        if weapon_model == self.weapon_name.as_deref() {
            return;
        }
        // Two-handed weapons put the left hand on the handle (R10-03)
        self.animator.set_weapon(weapon_model);
        match weapon_model {
            Some(wname) => match pack.find(wname) {
                Some(model) => {
                    self.weapon_mesh = Some(GpuMesh::new(device, wname, &model.vertices));
                    self.weapon_name = Some(wname.to_string());
                }
                None => {
                    eprintln!("player_visual: weapon model '{wname}' not found in pack; skipping drawing weapon");
                    self.weapon_mesh = None;
                    self.weapon_name = None;
                }
            },
            None => {
                self.weapon_mesh = None;
                self.weapon_name = None;
            }
        }
    }

    /// Swaps the shield held on the left forearm (None: no shield) (V10 P3 RG).
    #[allow(dead_code)] // unused by the humanoid_view example, which includes this file
    pub fn set_shield(&mut self, device: &wgpu::Device, pack: &ModelPack, shield_model: Option<&str>) {
        if shield_model == self.shield_name.as_deref() {
            return;
        }
        match shield_model.and_then(|name| pack.find(name).map(|m| (name, m))) {
            Some((name, model)) => {
                self.shield_mesh = Some(GpuMesh::new(device, name, &model.vertices));
                self.shield_name = Some(name.to_string());
            }
            None => {
                self.shield_mesh = None;
                self.shield_name = None;
            }
        }
    }

    /// The shield batch on the left forearm, if a shield is held. `bones` starts at `bone_base`.
    #[allow(dead_code)] // unused by the humanoid_view example, which includes this file
    pub fn shield_batch(&self, char_world: Mat4, bones: &[Mat4], bone_base: usize) -> Option<SkinnedBatch<'_>> {
        let mesh = self.shield_mesh.as_ref()?;
        let joint = self.left_arm_joint?;
        let skin = bones.get(bone_base..bone_base + self.rig.joint_count())?;
        let name = self.shield_name.as_deref().unwrap_or("");
        let world = weapon_world_matrix_named(char_world, &self.rig, skin, joint, name);
        Some(SkinnedBatch {
            lod: 0,
            mesh,
            instances: vec![SkinInstance::new(world, 0)],
        })
    }

    #[allow(dead_code)]
    pub fn rig(&self) -> &Rig {
        &self.rig
    }

    #[allow(dead_code)]
    pub fn hand_joint(&self) -> usize {
        self.hand_joint
    }

    #[allow(dead_code)]
    pub fn chest_joint(&self) -> Option<usize> {
        self.chest_joint
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pack::Model;

    #[test]
    fn player_visual_picks_fallback_when_mesh_missing() {
        let fallback_model = Model {
            name: "box".into(),
            folder: "characters".into(),
            vertices: vec![],
            bounds_min: [0.0; 3],
            bounds_max: [1.0; 3],
            markers: vec![],
            colliders: vec![],
            skeleton: None,
            clips: vec![],
        };
        let pack = ModelPack::new(vec![fallback_model]);

        let picked = pick_model_or_fallback(&pack, "missing_mesh", Some("box"));
        assert!(picked.is_some());
        assert_eq!(picked.unwrap().name, "box");

        let picked_primary = pick_model_or_fallback(&pack, "box", Some("other"));
        assert!(picked_primary.is_some());
        assert_eq!(picked_primary.unwrap().name, "box");

        let picked_none = pick_model_or_fallback(&pack, "missing_mesh", Some("missing_fallback"));
        assert!(picked_none.is_none());
    }
}

