//! Tests for the occlusion pass: basic hiding, occluder filtering, and randomized
//! conservative checks against analytic ray/box tests.

use engine::render::Camera;
use glam::{Mat4, Vec3, Vec4};

use super::config::CullConfig;
use super::occluder::{world_bounds, world_occluder};
use super::*;
use crate::props::Placed;

fn cfg() -> CullConfig {
    CullConfig {
        occlusion: true,
        buffer_width: 96,
        buffer_height: 54,
        max_occluders: 16,
        occluder_shrink: 0.6,
        min_occluder_size: 1.0,
        occluder_near: 1.5,
    }
}

fn camera() -> Camera {
    Camera { position: Vec3::ZERO, ..Default::default() }
}

fn box3(min: [f32; 3], max: [f32; 3]) -> Occluder {
    Occluder { min: Vec3::from(min), max: Vec3::from(max) }
}

struct FakeSource {
    boxes: Vec<Option<LocalBox>>,
}

impl OccluderSource for FakeSource {
    fn occluder_box(&self, model: usize) -> Option<LocalBox> {
        self.boxes.get(model).copied().flatten()
    }
}

fn placed_at(model: usize, position: Vec3) -> Placed {
    Placed { model, matrix: Mat4::from_translation(position), centre: position }
}

#[test]
fn object_behind_box_is_culled_and_partly_visible_is_kept() {
    let cam = camera();
    let vp = cam.view_proj(16.0 / 9.0);
    let buf = OcclusionBuffer::build(&[box3([-8.0, -8.0, -31.0], [8.0, 8.0, -29.0])], vp, cam.near, &cfg());
    assert!(buf.hides_aabb(Vec3::new(-1.0, -1.0, -41.0), Vec3::new(1.0, 1.0, -39.0)), "object behind the box");
    assert!(!buf.hides_aabb(Vec3::new(12.0, -1.0, -41.0), Vec3::new(14.0, 1.0, -39.0)), "object beside the box");
    assert!(!buf.hides_aabb(Vec3::new(-1.0, 12.0, -41.0), Vec3::new(1.0, 14.0, -39.0)), "object above the box");
    assert!(!buf.hides_aabb(Vec3::new(-1.0, -1.0, -27.0), Vec3::new(1.0, 1.0, -25.0)), "object in front");
}

#[test]
fn camera_inside_or_near_an_occluder_ignores_it() {
    let c = cfg();
    let source = FakeSource { boxes: vec![Some(LocalBox { centre: Vec3::ZERO, half: Vec3::splat(5.0) })] };
    let one = |p: Vec3| [placed_at(0, p)];
    assert!(collect_occluders(one(Vec3::ZERO).iter(), &source, Vec3::ZERO, &c).is_empty(), "camera inside");
    assert!(
        collect_occluders(one(Vec3::new(10.0, 0.0, 0.0)).iter(), &source, Vec3::new(4.0, 0.0, 0.0), &c).is_empty(),
        "camera 1 m from the box face (near 1.5)"
    );
    let kept = collect_occluders(one(Vec3::new(10.0, 0.0, 0.0)).iter(), &source, Vec3::new(2.0, 0.0, 0.0), &c);
    assert_eq!(kept.len(), 1, "camera 3 m away keeps the occluder");
}

#[test]
fn only_the_nearest_n_occluders_are_kept() {
    let mut c = cfg();
    c.max_occluders = 2;
    let source = FakeSource { boxes: vec![Some(LocalBox { centre: Vec3::ZERO, half: Vec3::splat(5.0) })] };
    let placed = [
        placed_at(0, Vec3::new(0.0, 0.0, -30.0)),
        placed_at(0, Vec3::new(0.0, 0.0, -20.0)),
        placed_at(0, Vec3::new(0.0, 0.0, -10.0)),
    ];
    let got = collect_occluders(placed.iter(), &source, Vec3::ZERO, &c);
    assert_eq!(got.len(), 2);
    assert!(got[0].max.z > got[1].max.z, "nearest first");
    assert!(got.iter().all(|o| o.min.z >= -25.0), "the far one at -30 is dropped");
}

#[test]
fn world_occluder_stays_inside_the_rotated_model_box() {
    let local = LocalBox { centre: Vec3::new(0.0, 2.0, 0.0), half: Vec3::new(3.0, 2.0, 8.0) };
    for yaw in [0.0, 0.3, 0.7, 1.2, 2.5] {
        let m = Mat4::from_rotation_y(yaw) * Mat4::from_scale(Vec3::splat(1.5));
        let o = world_occluder(&local, &m).expect("finite box");
        let inv = m.inverse();
        for corner in o.corners() {
            let l = inv.transform_point3(corner);
            assert!((l.x - local.centre.x).abs() <= local.half.x + 1e-4, "yaw {yaw}: x {} outside", l.x);
            assert!((l.y - local.centre.y).abs() <= local.half.y + 1e-4, "yaw {yaw}: y {} outside", l.y);
            assert!((l.z - local.centre.z).abs() <= local.half.z + 1e-4, "yaw {yaw}: z {} outside", l.z);
        }
    }
}

/// Entry distance of a ray into an axis-aligned box, or None when it misses.
fn ray_box(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let mut tmin = 0.0_f32;
    let mut tmax = f32::INFINITY;
    for i in 0..3 {
        let (o, d) = (origin[i], dir[i]);
        if d.abs() < 1e-9 {
            if o < min[i] || o > max[i] {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let (mut t1, mut t2) = ((min[i] - o) * inv, (max[i] - o) * inv);
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    Some(tmin)
}

/// A small deterministic xorshift, so the random tests are the same every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn f32(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u32 << 24) as f32
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f32()
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn point_in(&mut self, min: Vec3, max: Vec3) -> Vec3 {
        min + (max - min) * Vec3::new(self.f32(), self.f32(), self.f32())
    }
}

fn random_camera(rng: &mut Rng) -> Camera {
    Camera {
        position: Vec3::new(rng.range(-20.0, 20.0), rng.range(-2.0, 8.0), rng.range(-20.0, 20.0)),
        yaw: rng.range(-std::f32::consts::PI, std::f32::consts::PI),
        pitch: rng.range(-0.8, 0.8),
        ..Default::default()
    }
}

/// Puts a box in front of `cam` in its own view axes.
fn in_view(cam: &Camera, forward: f32, side: f32, up: f32) -> Vec3 {
    let f = cam.forward();
    let r = f.cross(Vec3::Y).normalize_or(Vec3::X);
    let u = r.cross(f);
    cam.position + f * forward + r * side + u * up
}

#[test]
fn random_objects_that_are_culled_are_really_blocked() {
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    let mut hidden_total = 0;
    for trial in 0..30 {
        let cam = random_camera(&mut rng);
        let vp = cam.view_proj(16.0 / 9.0);
        let occluders: Vec<Occluder> = (0..1 + rng.below(5))
            .map(|_| {
                let half = Vec3::new(rng.range(3.0, 12.0), rng.range(3.0, 12.0), rng.range(3.0, 12.0));
                let centre = in_view(&cam, rng.range(15.0, 50.0), rng.range(-15.0, 15.0), rng.range(-8.0, 8.0));
                Occluder { min: centre - half, max: centre + half }
            })
            .collect();
        let buf = OcclusionBuffer::build(&occluders, vp, cam.near, &cfg());
        for _ in 0..25 {
            let half = Vec3::new(rng.range(0.5, 4.0), rng.range(0.5, 4.0), rng.range(0.5, 4.0));
            let centre = in_view(&cam, rng.range(20.0, 90.0), rng.range(-25.0, 25.0), rng.range(-12.0, 12.0));
            let (min, max) = (centre - half, centre + half);
            if !buf.hides_aabb(min, max) {
                continue;
            }
            hidden_total += 1;
            let mut samples = vec![];
            for i in 0..8 {
                samples.push(Vec3::new(
                    if i & 1 == 0 { min.x } else { max.x },
                    if i & 2 == 0 { min.y } else { max.y },
                    if i & 4 == 0 { min.z } else { max.z },
                ));
            }
            samples.extend((0..40).map(|_| rng.point_in(min, max)));
            for p in samples {
                let dir = p - cam.position;
                let blocked = occluders.iter().any(|o| {
                    ray_box(cam.position, dir, o.min, o.max).is_some_and(|t| t <= 1.0 + 1e-4)
                });
                assert!(blocked, "trial {trial}: culled object at {p:?} is visible");
            }
        }
    }
    assert!(hidden_total > 0, "the random scenes should cull something");
}

#[test]
fn covered_pixels_are_backed_by_an_occluder() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    for _ in 0..20 {
        let cam = random_camera(&mut rng);
        let vp = cam.view_proj(16.0 / 9.0);
        let occluders: Vec<Occluder> = (0..1 + rng.below(6))
            .map(|_| {
                let half = Vec3::new(rng.range(2.0, 10.0), rng.range(2.0, 10.0), rng.range(2.0, 10.0));
                let centre = in_view(&cam, rng.range(10.0, 45.0), rng.range(-12.0, 12.0), rng.range(-6.0, 6.0));
                Occluder { min: centre - half, max: centre + half }
            })
            .collect();
        let buf = OcclusionBuffer::build(&occluders, vp, cam.near, &cfg());
        let inv = vp.inverse();
        let (w, h) = buf.dimensions();
        for y in 0..h {
            for x in 0..w {
                let stored = buf.depth_at(x, y);
                if !stored.is_finite() {
                    continue;
                }
                let ndc = glam::Vec2::new(
                    ((x as f32 + 0.5) / w as f32) * 2.0 - 1.0,
                    1.0 - ((y as f32 + 0.5) / h as f32) * 2.0,
                );
                let p = inv * Vec4::new(ndc.x, ndc.y, 0.5, 1.0);
                let p = p.truncate() / p.w;
                let dir = p - cam.position;
                let nearest_hit = occluders
                    .iter()
                    .filter_map(|o| ray_box(cam.position, dir, o.min, o.max))
                    .map(|t| (vp * (cam.position + dir * t).extend(1.0)).w)
                    .fold(f32::INFINITY, f32::min);
                assert!(
                    nearest_hit <= stored + 1e-3,
                    "pixel ({x}, {y}) stores {stored} but the nearest occluder hit is {nearest_hit}"
                );
            }
        }
    }
}

const FLOOR_MIN: Vec3 = Vec3::new(-12.0, 0.0, -12.0);
const FLOOR_MAX: Vec3 = Vec3::new(12.0, 3.8, 12.0);

/// Model 0 is a 24 m tower floor: its inner box keeps 0.6 of the footprint, full height.
fn floor_source() -> FakeSource {
    let inner = LocalBox { centre: Vec3::new(0.0, 1.9, 0.0), half: Vec3::new(7.2, 1.9, 7.2) };
    FakeSource { boxes: vec![Some(inner)] }
}

/// A 10-floor tower at `pos` (stacked 3.8 m floor parts, all model 0).
fn tower(pos: Vec3) -> Vec<Placed> {
    (0..10)
        .map(|i| {
            let y = i as f32 * 3.8;
            Placed {
                model: 0,
                matrix: Mat4::from_translation(pos + Vec3::Y * y),
                centre: pos + Vec3::Y * (y + 1.9),
            }
        })
        .collect()
}

#[test]
fn tower_behind_a_front_row_tower_is_culled_with_every_part() {
    // Street canyon: camera at street level looking down the street (-Z). The back tower sits on
    // the same line of sight as the front-left tower, so the front tower must hide all of it.
    let cam = Camera { position: Vec3::new(0.0, 1.7, 0.0), ..Default::default() };
    let vp = cam.view_proj(16.0 / 9.0);
    let source = floor_source();
    let front_left = tower(Vec3::new(-26.0, 0.0, -40.0));
    let front_right = tower(Vec3::new(26.0, 0.0, -40.0));
    let back = tower(Vec3::new(-52.0, 0.0, -80.0));
    let all: Vec<Placed> = front_left.iter().chain(&front_right).chain(&back).copied().collect();

    let occ = collect_occluders(all.iter(), &source, cam.position, crate::view_cull::config());
    assert_eq!(occ.len(), 3, "each tower's floors make one occluder column, got {}", occ.len());
    let buf = OcclusionBuffer::build(&occ, vp, cam.near, crate::view_cull::config());

    let part_boxes: Vec<(Vec3, Vec3)> = back.iter().map(|p| world_bounds(FLOOR_MIN, FLOOR_MAX, &p.matrix)).collect();
    for (p, (min, max)) in back.iter().zip(&part_boxes) {
        assert!(buf.hides_aabb(*min, *max), "back tower part at {:?} is visible", p.centre);
    }
    let min = part_boxes.iter().fold(Vec3::splat(f32::INFINITY), |a, b| a.min(b.0));
    let max = part_boxes.iter().fold(Vec3::splat(f32::NEG_INFINITY), |a, b| a.max(b.1));
    assert!(buf.hides_aabb(min, max), "the back tower's cell box is visible");
}

#[test]
fn world_bounds_of_a_yawed_part_covers_its_corners() {
    let m = Mat4::from_translation(Vec3::new(5.0, 2.0, -3.0)) * Mat4::from_rotation_y(0.6);
    let (min, max) = world_bounds(FLOOR_MIN, FLOOR_MAX, &m);
    for i in 0..8 {
        let local = Vec3::new(
            if i & 1 == 0 { FLOOR_MIN.x } else { FLOOR_MAX.x },
            if i & 2 == 0 { FLOOR_MIN.y } else { FLOOR_MAX.y },
            if i & 4 == 0 { FLOOR_MIN.z } else { FLOOR_MAX.z },
        );
        let w = m.transform_point3(local);
        assert!(w.cmpge(min - Vec3::splat(1e-4)).all() && w.cmple(max + Vec3::splat(1e-4)).all());
    }
}

#[test]
fn only_closed_solid_models_may_occlude() {
    let names = crate::view_cull::occluder_names();
    for id in ["tw_stone_24_floor", "tw_brick_32_floor_b", "metro_hospital", "metro_police", "house_small"] {
        assert!(names.allows(id), "{id} is a closed solid model");
    }
    for id in [
        "tw_stone_24_floor_c",
        "tw_fallen_section",
        "tw_leaning_tower",
        "gas_station",
        "ruin",
        "shed",
        "tw_stone_24_base",
        "tw_interior_desk",
        "tw_landmark_mast",
        "base_floor",
        "metro_stairs",
    ] {
        assert!(!names.allows(id), "{id} must not occlude");
    }
}
