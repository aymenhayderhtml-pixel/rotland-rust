//! R87 hit hook: a wound mark where a hit lands, and on a strong hit (Gore Normal only) a limb
//! comes off. Called by `combat_glue::hit` after a hit that did damage. Rules: `game::gore`.
//! The skin matrices here are sampled exactly as `Zombies::pose` draws them (blend included), so a
//! mark sits on the same skin the player sees at the moment of the hit.

use game::gore::{is_strong_hit, pick_limb, subtree_of, LimbCut, LooseLimb, Wound};
use game::zombie::AnimClip;
use game::DamageInfo;
use glam::{Mat4, Vec3};

use super::gore_state::{GoreEvent, ZombieGore};
use super::rendering::DIE_HOLD_EPSILON;
use super::types::resolved_clip_name;
use super::Zombies;

/// Each joint's point in its own bind space: the rest pose seen through its skin matrix.
fn bind_points(rig: &engine::anim::Rig) -> Vec<Vec3> {
    let rest = rig.rest_pose();
    let rest_globals = rig.globals(rest);
    let mut rest_skin = vec![Mat4::IDENTITY; rest_globals.len()];
    rig.skin(rest, &mut rest_skin);
    rest_globals
        .iter()
        .zip(&rest_skin)
        .map(|(g, s)| s.inverse().transform_point3(g.w_axis.truncate()))
        .collect()
}

/// The index of the joint whose point is nearest `point`.
fn nearest_joint(points: &[Vec3], point: Vec3) -> Option<usize> {
    points
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.distance_squared(point).total_cmp(&b.1.distance_squared(point)))
        .map(|(j, _)| j)
}

impl Zombies {
    /// Marks the hit and maybe takes a limb. Returns true when the limb kills the zombie (the head).
    pub(super) fn gore_on_hit(&mut self, id: u64, damage: &DamageInfo) -> bool {
        let cfg = self.gore.cfg.clone();
        let Some(z) = self.list.iter().find(|z| z.id == id) else {
            return false;
        };
        if z.is_far {
            return false;
        }
        let Some(look) = self.looks.get(z.look) else {
            return false;
        };
        let name = resolved_clip_name(z, look);
        let Some(clip) = look.clip(name).or_else(|| look.clip("idle")) else {
            return false;
        };
        let t = if z.anim == AnimClip::Die {
            z.fade.time().min(clip.duration - DIE_HOLD_EPSILON).max(0.0)
        } else {
            z.fade.time()
        };
        let mut skins = vec![Mat4::IDENTITY; look.rig.joint_count()];
        match z.fade.blend().and_then(|(key, pt, w)| look.clip_by_key(key).map(|pc| (pc, pt, w))) {
            Some((prev, pt, w)) => look.rig.sample_blend(prev, pt, clip, t, w, &mut skins),
            None => look.rig.sample(clip, t, &mut skins),
        }
        let bind = bind_points(&look.rig);
        let origins: Vec<Vec3> = skins.iter().zip(&bind).map(|(s, b)| s.transform_point3(*b)).collect();

        let model = Mat4::from_translation(z.position + z.shove.pos) * Mat4::from_rotation_y(z.yaw);
        let inv = model.inverse();
        let explosion = damage.damage_type == "explosion";
        let hit_world = if explosion { z.position + Vec3::Y * cfg.explosion_hit_height_m } else { damage.hit_point };
        let hit = inv.transform_point3(hit_world);
        let normal = inv.transform_vector3(-damage.direction).normalize_or_zero();
        let zpos = z.position;
        let world_dir = damage.direction;

        if let Some(j) = nearest_joint(&origins, hit) {
            let q = skins[j].inverse().transform_point3(hit);
            let wound = Wound { joint: j, q, normal, age: 0.0 };
            self.gore.per.entry(id).or_default().wounds.push(wound, cfg.max_wounds_per_zombie);
        }

        if !is_strong_hit(&cfg, damage.amount, &damage.damage_type) {
            return false;
        }
        let radius = if explosion { cfg.explosion_limb_radius_m } else { cfg.limb_radius_m };
        let state = self.gore.per.get(&id).map(|g| g.limbs.clone()).unwrap_or_default();
        let joint_point = |name: &str| look.rig.joint_index(name).map(|j| origins[j]);
        let Some(limb) = pick_limb(&cfg, &state, &joint_point, hit, radius) else {
            return false;
        };
        let def = &cfg.limbs[limb];
        let Some(cut) = look.rig.joint_index(&def.cut) else {
            return false;
        };
        // The stump faces away from the body: along the bone from the parent joint out through the cut.
        let outward = look.rig.parents()[cut].map_or(Vec3::Y, |p| (origins[cut] - origins[p]).normalize_or_zero());
        let axis = skins[cut].inverse().transform_vector3(outward).normalize_or_zero();
        let cut_at = LimbCut {
            joint: cut,
            anchor: bind[cut],
            axis: if axis == Vec3::ZERO { Vec3::Y } else { axis },
            subtree: subtree_of(look.rig.parents(), cut),
        };
        let enabled = self.gore.limb_loss;
        let entry: &mut ZombieGore = self.gore.per.entry(id).or_default();
        let Some(outcome) = entry.limbs.lose(&cfg, limb, enabled, cut_at) else {
            return false;
        };
        let at = model.transform_point3(origins[cut]);
        let flat = Vec3::new(world_dir.x, 0.0, world_dir.z).normalize_or_zero();
        let vel = flat * cfg.loose_limb_throw_ms + Vec3::Y * cfg.loose_limb_up_ms;
        self.gore.loose.spawn(LooseLimb {
            owner: id,
            pos: at,
            vel,
            ground: zpos.y,
            yaw: 0.0,
            spin: cfg.loose_spin_rad_s,
            age: 0.0,
        });
        self.gore.events.push(GoreEvent { pos: at, dir: world_dir });
        outcome.lethal
    }
}
