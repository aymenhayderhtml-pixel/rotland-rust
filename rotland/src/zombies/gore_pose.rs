//! R87 drawing data for the zombies: a lost limb collapses onto its cut point in the skin matrices,
//! and wound marks and stumps are placed in world space. Pure maths; the meshes are in `crate::gore_view`.

use game::gore::is_fresh;
use glam::{Mat4, Quat, Vec3};

use super::gore_state::GoreDraws;
use super::Zombies;
use crate::blood_marks::{splat_matrix, BloodSplatInstance};

impl Zombies {
    /// Hides the lost limbs of zombie `id` in its skin matrices `bones` (its own slice), then adds
    /// its marks and stumps to `out`. `pos_inst` places points, `rot_inst` turns the normals.
    pub(super) fn gore_pose(&self, id: u64, pos_inst: Mat4, rot_inst: Mat4, bones: &mut [Mat4], out: &mut GoreDraws) {
        let Some(g) = self.gore.per.get(&id) else {
            return;
        };
        let cfg = &self.gore.cfg;
        for lost in &g.limbs.lost {
            let cut = &lost.cut;
            let Some(&skin_cut) = bones.get(cut.joint) else {
                continue;
            };
            let collapse = skin_cut * Mat4::from_translation(cut.anchor) * Mat4::from_scale(Vec3::ZERO);
            for &j in &cut.subtree {
                if let Some(b) = bones.get_mut(j) {
                    *b = collapse;
                }
            }
            let pos = pos_inst.transform_point3(collapse.transform_point3(Vec3::ZERO));
            let normal = rot_inst.transform_vector3(skin_cut.transform_vector3(cut.axis)).normalize_or_zero();
            let stump = BloodSplatInstance { pos, normal, yaw: 0.0, radius: cfg.stump_radius_m };
            out.stumps.push(splat_matrix(&stump, cfg.wound_lift_m));
        }
        for w in g.wounds.items() {
            if g.limbs.lost.iter().any(|l| l.cut.subtree.contains(&w.joint)) {
                continue;
            }
            let Some(&skin) = bones.get(w.joint) else {
                continue;
            };
            let pos = pos_inst.transform_point3(skin.transform_point3(w.q));
            let normal = rot_inst.transform_vector3(w.normal).normalize_or_zero();
            let mark = BloodSplatInstance { pos, normal, yaw: 0.0, radius: cfg.wound_radius_m };
            let m = splat_matrix(&mark, cfg.wound_lift_m);
            if is_fresh(w, cfg.wound_fresh_sec) {
                out.fresh.push(m);
            } else {
                out.dried.push(m);
            }
        }
    }

    /// Adds every flying limb piece to `out`.
    pub(super) fn gore_pose_loose(&self, out: &mut GoreDraws) {
        for it in self.gore.loose.items() {
            out.loose.push(Mat4::from_rotation_translation(Quat::from_rotation_y(it.yaw), it.pos));
        }
    }
}
