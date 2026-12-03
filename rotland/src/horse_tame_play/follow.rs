//! The tamed horse's movement (R51-06b): follow or stay, walls through the physics mover, water and
//! building interiors kept out, the catch-up teleport only to a free spot out of view, and the
//! drawn clip matched to how far the horse really moved.

use game::horse_herds::turn_towards;
use physics::{CharacterMover, PhysicsWorld};
use game::horses::{HorseConfig, follow_step};
use glam::{Vec2, Vec3};
use world::WorldGenerator;

use crate::horse_view::{HorseFrame, HorseSim};

/// Half the horse's length and width, and the most ground step it may climb (`free_spot`).
// new: DECISIONS 2026-12-01 (2.4 m horse: half length, the footprint the free spot must fit)
const HALF_LEN_M: f32 = 1.2;
// new: DECISIONS 2026-12-01 (half width of the horse's footprint)
const HALF_WID_M: f32 = 0.5;
// new: DECISIONS 2026-12-01 (most ground height change under the horse's footprint)
const MAX_STEP_M: f32 = 0.6;
// new: DECISIONS 2026-12-01 (height of the solid-thing check rays above the ground)
const CHECK_HEIGHT_M: f32 = 0.9;
// new: DECISIONS 2026-12-01 (view-cone dot: a spot this in front of the view is not used)
const IN_VIEW_DOT: f32 = 0.35;
/// The player is on the surface when the ground is this close to the feet (not a tunnel or a tower).
// new: DECISIONS 2026-12-01 (surface band: underground or up a tower waits)
const SURFACE_BAND_M: f32 = 1.5;
/// Speed below which the horse counts as standing still (its clip is idle).
// new: DECISIONS 2026-12-01 (standing-still speed for the drawn clip)
const STILL_MPS: f32 = 0.25;
/// Candidate offsets (m) tried around the catch-up spot before giving up.
const SPOT_OFFSETS: [(f32, f32); 7] = [(0.0, 0.0), (2.0, 0.0), (-2.0, 0.0), (0.0, 2.0), (0.0, -2.0), (2.0, 2.0), (-2.0, -2.0)];

/// True where the tamed horse must not walk: inside a lake or river, or in a building.
pub fn tamed_blocked(wgen: &WorldGenerator, x: f32, z: f32) -> bool {
    wgen.lake().is_some_and(|l| l.shore_distance(Vec2::new(x, z)) < 0.0)
        || wgen.rivers().water_at(x, z).is_some()
        || wgen.indoors(x, z)
}

/// True when the player stands where a horse may come: outdoors, in no boat, and at ground level.
pub fn surface_ok(player_y: f32, ground_y: f32, indoors: bool, in_boat: bool) -> bool {
    !indoors && !in_boat && (player_y - ground_y).abs() <= SURFACE_BAND_M
}

fn in_view(point: Vec3, player: Vec3, forward: Vec3) -> bool {
    let off = Vec2::new(point.x - player.x, point.z - player.z);
    let fwd = Vec2::new(forward.x, forward.z);
    if off.length_squared() < 1e-6 || fwd.length_squared() < 1e-6 {
        return false;
    }
    off.normalize().dot(fwd.normalize()) >= IN_VIEW_DOT
}

/// A ground point near `cand` where a 2.4 m horse fits: dry, outdoors, flat under its footprint,
/// out of view, and with no solid thing (wall, prop, car) in the way. `None` when none fits.
pub fn free_spot(f: &HorseFrame, cand: Vec3) -> Option<Vec3> {
    let view = Some((f.player, f.camera_forward));
    SPOT_OFFSETS.iter().find_map(|&(dx, dz)| {
        let p = cand + Vec3::new(dx, 0.0, dz);
        spot_fits(f.wgen, f.physics, f.ground, p, view).then(|| Vec3::new(p.x, (f.ground)(p.x, p.z), p.z))
    })
}

/// A ground point near `cand` where a bought horse may appear (R52-10): the same rules as `free_spot`
/// but without the out-of-view rule, because a horse bought at the dealer stands in front of the player.
/// `None` when no offset fits (a wall, water, a building), so the purchase is refused.
pub fn purchase_spot(wgen: &WorldGenerator, physics: &PhysicsWorld, ground: &dyn Fn(f32, f32) -> f32, cand: Vec3) -> Option<Vec3> {
    SPOT_OFFSETS.iter().find_map(|&(dx, dz)| {
        let p = cand + Vec3::new(dx, 0.0, dz);
        spot_fits(wgen, physics, ground, p, None).then(|| Vec3::new(p.x, ground(p.x, p.z), p.z))
    })
}

/// The spot test. `view` is the player's position and the camera's forward when the out-of-view rule
/// applies (`free_spot`); `None` skips that rule (`purchase_spot`).
fn spot_fits(wgen: &WorldGenerator, physics: &PhysicsWorld, ground: &dyn Fn(f32, f32) -> f32, p: Vec3, view: Option<(Vec3, Vec3)>) -> bool {
    if tamed_blocked(wgen, p.x, p.z) || view.is_some_and(|(player, forward)| in_view(p, player, forward)) {
        return false;
    }
    let g = ground(p.x, p.z);
    let corners = [
        Vec2::new(HALF_LEN_M, HALF_WID_M),
        Vec2::new(HALF_LEN_M, -HALF_WID_M),
        Vec2::new(-HALF_LEN_M, HALF_WID_M),
        Vec2::new(-HALF_LEN_M, -HALF_WID_M),
    ];
    for c in corners {
        let (x, z) = (p.x + c.x, p.z + c.y);
        if tamed_blocked(wgen, x, z) || (ground(x, z) - g).abs() > MAX_STEP_M {
            return false;
        }
    }
    // Eight rays at chest-low height reach the horse's length: any hit is a solid thing in the way
    let origin = Vec3::new(p.x, g + CHECK_HEIGHT_M, p.z);
    (0..8).all(|i| {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        physics.raycast(origin, Vec3::new(a.cos(), 0.0, a.sin()), HALF_LEN_M + 0.6).is_none()
    })
}

/// The gait a logical clip plays at, in m/s (walk, trot, gallop; anything else stands).
fn gait_speed(clip: &str, cfg: &HorseConfig) -> f32 {
    match clip {
        "gallop" => cfg.gallop_speed_mps,
        "trot" => cfg.trot_speed_mps,
        "walk" => cfg.walk_speed_mps,
        _ => 0.0,
    }
}

/// The clip to draw: the gait clip, but a horse that is blocked (moving much slower than its gait)
/// shows a slower clip or stands, so it never gallops on the spot.
pub fn drawn_clip(gait: &str, measured_mps: f32, cfg: &HorseConfig) -> &'static str {
    let wanted = gait_speed(gait, cfg);
    if wanted <= 0.0 || measured_mps < STILL_MPS {
        "idle"
    } else if measured_mps < 0.5 * wanted {
        "walk"
    } else {
        match gait {
            "gallop" => "gallop",
            "trot" => "trot",
            _ => "walk",
        }
    }
}

fn flat_len(v: Vec3) -> f32 {
    Vec2::new(v.x, v.z).length()
}

/// The horse's collision body for the mover: a 2.4 m horse, about 1.6 m tall at the withers.
// new: DECISIONS 2026-12-01 (tamed horse collision capsule radius)
const BODY_RADIUS_M: f32 = 0.6;
// new: DECISIONS 2026-12-01 (tamed horse collision capsule height)
const BODY_HEIGHT_M: f32 = 1.6;
/// How far a blocked spot is searched for a free point to walk out to.
// new: DECISIONS 2026-12-01 (search radius to leave a blocked spot)
const LEAVE_RING_MAX_M: f32 = 6.0;
// new: DECISIONS 2026-12-01 (search step of the leave ring)
const LEAVE_RING_STEP_M: f32 = 0.5;
/// How far a horse standing on a blocked spot steps out per frame.
// new: DECISIONS 2026-12-01 (step out of a blocked spot per frame)
const LEAVE_STEP_M: f32 = 0.3;

/// The collision body the tamed horse walks with (`follow_step` gives the wish, this walks it).
pub fn horse_mover() -> CharacterMover {
    CharacterMover::new(BODY_RADIUS_M, BODY_HEIGHT_M)
}

/// The planar position a horse moves to, with the edges handled. A wish that enters a blocked spot
/// is cut down to the part that is still free: the x-only move, then the z-only move, so the horse
/// slides along a wall or a shore. A horse already on a blocked spot steps towards the nearest free
/// point, so it always gets out. Returns the new `(x, z)`.
pub fn slide_xz(old: Vec2, wish: Vec2, blocked: &dyn Fn(Vec2) -> bool) -> Vec2 {
    if !blocked(old) {
        if !blocked(wish) {
            return wish;
        }
        let x_only = Vec2::new(wish.x, old.y);
        if !blocked(x_only) {
            return x_only;
        }
        let z_only = Vec2::new(old.x, wish.y);
        if !blocked(z_only) {
            return z_only;
        }
        return old;
    }
    let mut ring = LEAVE_RING_STEP_M;
    while ring <= LEAVE_RING_MAX_M {
        let steps = 16;
        for i in 0..steps {
            let a = i as f32 * std::f32::consts::TAU / steps as f32;
            let free = old + Vec2::new(a.cos(), a.sin()) * ring;
            if !blocked(free) {
                return old + (free - old).normalize_or_zero() * LEAVE_STEP_M.min(ring);
            }
        }
        ring += LEAVE_RING_STEP_M;
    }
    old
}

/// Steps the tamed horse one frame. It waits (idle) while the player is underground, up a tower,
/// indoors or in a boat. Otherwise `follow_step` gives its wish, the mover walks it (walls stop
/// it), the edges of water and buildings are slid along, and its feet are set to the terrain under
/// it every frame (`f.ground`): never hovering, never sinking, on slopes and over steps.
pub fn step_tamed(sim: &mut HorseSim, f: &HorseFrame) {
    sim.tamed_steps += 1;
    // R53-07: a fleeing or dead horse is moved by `react::flee_move` (no follow wish)
    if sim.danger.is_fleeing() || sim.danger.is_dead() {
        return;
    }
    let turn_rate = sim.herds.config.turn_rate_deg_per_sec.to_radians() * f.dt;
    let cfg = &sim.config;
    let Some(t) = sim.tamed.as_mut() else {
        return;
    };
    if !f.on_surface {
        t.speed = 0.0;
        t.clip = "idle".to_string();
        sim.tamed_draw_clip = "idle".to_string();
        return;
    }
    let (old_pos, old_yaw) = (t.position, t.yaw);
    let spot = |c: Vec3| free_spot(f, c);
    let wish = follow_step(t, f.player, f.camera_forward, &spot, cfg);
    if t.position.distance(old_pos) > 1e-3 {
        // A catch-up teleport: the yaw is set at once, and it stands for this frame
        t.speed = 0.0;
        t.clip = "idle".to_string();
        sim.tamed_draw_clip = "idle".to_string();
        sim.tame_teleports += 1;
        return;
    }
    t.yaw = turn_towards(old_yaw, t.yaw, turn_rate);
    move_tamed(sim, f, old_pos, wish);
}

/// Walks the tamed horse from `old_pos` by the wish (m/s): the mover stops at solids, the edges of
/// water and buildings are slid along, and the feet are set to the terrain. Sets its speed and clip.
pub fn move_tamed(sim: &mut HorseSim, f: &HorseFrame, old_pos: Vec3, wish: Vec3) {
    let Some(t) = sim.tamed.as_mut() else {
        return;
    };
    let moved = f.mover.move_and_slide(f.physics, old_pos, wish, f.dt);
    let wished = Vec2::new(moved.position.x, moved.position.z);
    let old_xz = Vec2::new(old_pos.x, old_pos.z);
    let next_xz = slide_xz(old_xz, wished, &|p: Vec2| tamed_blocked(f.wgen, p.x, p.y));
    let ground = (f.ground)(next_xz.x, next_xz.y);
    let next = Vec3::new(next_xz.x, ground, next_xz.y);
    let measured = flat_len(next - old_pos) / f.dt.max(1e-4);
    t.position = next;
    t.speed = measured;
    sim.tamed_draw_clip = drawn_clip(&t.clip, measured, &sim.config).to_string();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horse_tame_follow_drawn_clip_matches_real_speed() {
        let cfg = HorseConfig::default();
        assert_eq!(drawn_clip("gallop", 0.0, &cfg), "idle", "blocked on the spot shows idle");
        assert_eq!(drawn_clip("gallop", 2.0, &cfg), "walk", "slower than half the gait shows walk");
        assert_eq!(drawn_clip("gallop", 8.5, &cfg), "gallop");
        assert_eq!(drawn_clip("trot", 3.0, &cfg), "trot");
        assert_eq!(drawn_clip("walk", 1.5, &cfg), "walk");
        assert_eq!(drawn_clip("idle", 1.5, &cfg), "idle");
    }

    #[test]
    fn horse_tame_follow_surface_rule_waits_underground_up_towers_and_indoors() {
        assert!(surface_ok(10.0, 10.2, false, false));
        assert!(!surface_ok(4.0, 10.0, false, false), "underground: waits");
        assert!(!surface_ok(16.0, 10.0, false, false), "up a tower: waits");
        assert!(!surface_ok(10.0, 10.0, true, false), "indoors: waits");
        assert!(!surface_ok(10.0, 10.0, false, true), "in a boat: waits");
    }

    #[test]
    fn horse_tame_follow_view_cone_blocks_spots_in_front() {
        let player = Vec3::ZERO;
        let fwd = Vec3::new(0.0, 0.0, -1.0);
        assert!(in_view(Vec3::new(0.0, 0.0, -10.0), player, fwd), "straight ahead is in view");
        assert!(!in_view(Vec3::new(0.0, 0.0, 10.0), player, fwd), "behind is out of view");
        assert!(!in_view(Vec3::new(10.0, 0.0, 0.0), player, fwd), "beside the view is out of view");
    }
}
