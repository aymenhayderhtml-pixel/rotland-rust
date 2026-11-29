//! Walkable and solid colliders for one subway station (pure, no physics).
//!
//! Every collider is a convex point set (a box or a smooth ramp wedge), in world XYZ. The game
//! feeds them to physics and the walk test checks the route with them. Numbers come from
//! `data/subway.json` (see `SubwayStation::layout`), except the few tagged constants below.

use glam::{Vec2, Vec3};

use crate::metro::subway::{SubwayStation, platform_track_z};

/// Steepest ramp a walker can use (walk test). // new: DECISIONS 2026-11-28 (ramp slope limit)
pub const RAMP_MAX_DEG: f32 = 35.0;
/// Height of the kiosk railings above the street. // new: DECISIONS 2026-11-28 (railing height)
const RAILING_HEIGHT_M: f32 = 1.0;
/// Car floor sits this far above the platform floor. // new: DECISIONS 2026-11-28 (car step)
const CAR_FLOOR_LIFT_M: f32 = 0.1;
/// Thickness of the rubble plug at each platform end. // new: DECISIONS 2026-11-28 (plug depth)
const RUBBLE_DEPTH_M: f32 = 1.5;
/// Street step used for the walk path, past the kiosk front. // new: DECISIONS 2026-11-28
const STREET_STEP_M: f32 = 2.0;

/// A station-frame rectangle: x in `[x0, x1]`, z in `[z0, z1]`.
#[derive(Clone, Copy)]
struct Rect {
    x0: f32,
    x1: f32,
    z0: f32,
    z1: f32,
}

impl Rect {
    fn centred(c: [f32; 2], size: [f32; 2]) -> Rect {
        Rect {
            x0: c[0] - size[0] * 0.5,
            x1: c[0] + size[0] * 0.5,
            z0: c[1] - size[1] * 0.5,
            z1: c[1] + size[1] * 0.5,
        }
    }
}

/// Every collider of one station, as convex world-space point sets (both platform ends closed).
pub fn station_colliders(st: &SubwayStation) -> Vec<Vec<[f32; 3]>> {
    station_colliders_open(st, [false, false])
}

/// Every collider of one station. `open_ends` (index 0 = x0 end, 1 = x1 end) marks the platform
/// ends that open into a tunnel: those get no rubble plug.
pub fn station_colliders_open(st: &SubwayStation, open_ends: [bool; 2]) -> Vec<Vec<[f32; 3]>> {
    let data = &st.layout;
    let (sizes, plan, t) = (data.sizes, data.plan, data.wall_thickness_m);
    let (g, h, p) = (st.ground_y, st.hall_floor_y, st.platform_floor_y);
    let hall = Rect::centred(plan.hall_centre_m, sizes.hall_m);
    let track_z = platform_track_z(data);
    let plat = Rect {
        x0: plan.platform_centre_m[0] - sizes.platform_m[0] * 0.5,
        x1: plan.platform_centre_m[0] + sizes.platform_m[0] * 0.5,
        z0: track_z,
        z1: plan.platform_centre_m[1] + sizes.platform_m[1] * 0.5,
    };
    let stair = (-sizes.stair_opening_m[0] * 0.5, sizes.stair_opening_m[0] * 0.5);
    let kiosks: Vec<Rect> = plan.kiosk_centres_m.iter().map(|c| Rect::centred(*c, sizes.kiosk_m)).collect();
    let holes: Vec<(f32, f32)> = kiosks.iter().map(|k| (k.x0, k.x1)).collect();
    let kiosk_z0 = kiosks.iter().map(|k| k.z0).fold(f32::MAX, f32::min);
    let b = Walls { st, t };
    // Floors, the earth between hall and platform (solid), and the stair ramp.
    let mut out = vec![b.boxed(hall.x0, hall.x1, hall.z0, hall.z1, h - t, h)];
    out.push(b.boxed(plat.x0, plat.x1, plat.z0, plat.z1, p - t, p));
    out.push(b.boxed(plat.x0, stair.0, plat.z1, hall.z0, p, h));
    out.push(b.boxed(stair.1, plat.x1, plat.z1, hall.z0, p, h));
    out.push(b.ramp(stair.0, stair.1, (hall.z0, h), (plat.z1, p)));

    // Ceilings: hall (open over the kiosk shafts) and platform.
    let hall_top = h + data.depths.hall_height_m;
    out.push(b.boxed(hall.x0, hall.x1, hall.z0, kiosk_z0, hall_top, hall_top + t));
    for (x0, x1) in minus((hall.x0, hall.x1), &holes) {
        out.push(b.boxed(x0, x1, kiosk_z0, hall.z1, hall_top, hall_top + t));
    }
    let plat_top = p + data.depths.platform_height_m;
    out.push(b.boxed(plat.x0, plat.x1, plat.z0, plat.z1, plat_top, plat_top + t));

    // Hall walls: the stair side (gap at the stair), the far sides, the kiosk side (shaft gaps).
    out.push(b.boxed(hall.x0 - t, hall.x0, hall.z0, hall.z1, h, hall_top));
    out.push(b.boxed(hall.x1, hall.x1 + t, hall.z0, hall.z1, h, hall_top));
    for (x0, x1) in [(hall.x0, stair.0), (stair.1, hall.x1)] {
        out.push(b.boxed(x0, x1, hall.z0 - t, hall.z0, h, hall_top));
    }
    for (x0, x1) in minus((hall.x0, hall.x1), &holes) {
        out.push(b.boxed(x0, x1, hall.z1, hall.z1 + t, h, hall_top));
    }

    // Kiosks: the shaft ramp (street to hall floor) and its two railings.
    for k in &kiosks {
        out.push(b.ramp(k.x0, k.x1, (k.z1, g), (k.z0, h)));
        out.push(b.boxed(k.x0 - t, k.x0, k.z0, k.z1, h, g + RAILING_HEIGHT_M));
        out.push(b.boxed(k.x1, k.x1 + t, k.z0, k.z1, h, g + RAILING_HEIGHT_M));
    }

    // Rubble plugs at each closed platform end (no walking through); an open end is a tunnel mouth.
    let rubble_top = p + data.tunnel_rubble_height_m;
    if !open_ends[0] {
        out.push(b.boxed(plat.x0, plat.x0 + RUBBLE_DEPTH_M, plat.z0, plat.z1, p, rubble_top));
    }
    if !open_ends[1] {
        out.push(b.boxed(plat.x1 - RUBBLE_DEPTH_M, plat.x1, plat.z0, plat.z1, p, rubble_top));
    }

    // Train: floor, roof, and each car's walls with a door gap on the platform side.
    let (cars, car_len, car_w, car_h) = (sizes.train_cars, sizes.car_length_m, sizes.car_width_m, sizes.car_height_m);
    let train_x0 = plan.platform_centre_m[0] - car_len * cars as f32 * 0.5;
    let car_floor = p + CAR_FLOOR_LIFT_M;
    let car_roof = p + car_h;
    for i in 0..cars {
        let x0 = train_x0 + car_len * i as f32;
        let x1 = x0 + car_len;
        let z0 = track_z;
        let z1 = track_z + car_w;
        let mid = (x0 + x1) * 0.5;
        let gap = sizes.door_gap_m * 0.5;
        out.push(b.boxed(x0, x1, z0, z1, p - t, car_floor));
        out.push(b.boxed(x0, x1, z0, z1, car_roof, car_roof + t));
        out.push(b.boxed(x0, x1, z0, z0 + t, car_floor, car_roof));
        out.push(b.boxed(x0, mid - gap, z1 - t, z1, car_floor, car_roof));
        out.push(b.boxed(mid + gap, x1, z1 - t, z1, car_floor, car_roof));
        // Lintel over the door: the opening is `doorHeightM` tall above the car floor.
        out.push(b.boxed(mid - gap, mid + gap, z1 - t, z1, car_floor + sizes.door_height_m, car_roof));
        out.push(b.boxed(x0, x0 + t, z0, z1, car_floor, car_roof));
        out.push(b.boxed(x1 - t, x1, z0, z1, car_floor, car_roof));
    }
    out
}

/// Box and ramp builders for one station (keeps the wall thickness in one place).
struct Walls<'a> {
    st: &'a SubwayStation,
    t: f32,
}

impl Walls<'_> {
    /// Solid box in the station frame (x, z rect; y from `y0` to `y1`), 8 world points.
    fn boxed(&self, x0: f32, x1: f32, z0: f32, z1: f32, y0: f32, y1: f32) -> Vec<[f32; 3]> {
        let mut pts = Vec::with_capacity(8); // new: DECISIONS 2026-11-28 (8 corners of a box or wedge)
        for (x, z) in [(x0, z0), (x1, z0), (x1, z1), (x0, z1)] {
            let w = self.st.to_world(Vec2::new(x, z));
            pts.push([w.x, y0, w.y]);
            pts.push([w.x, y1, w.y]);
        }
        pts
    }

    /// Smooth ramp across `x0..x1`: its top runs from `a` to `b` as `(z, y)` pairs, with the
    /// solid part `t` metres under the top surface. 8 world points.
    fn ramp(&self, x0: f32, x1: f32, a: (f32, f32), b: (f32, f32)) -> Vec<[f32; 3]> {
        let mut pts = Vec::with_capacity(8); // new: DECISIONS 2026-11-28 (8 corners of a box or wedge)
        for x in [x0, x1] {
            for (z, y) in [a, b] {
                let w = self.st.to_world(Vec2::new(x, z));
                pts.push([w.x, y, w.y]);
                pts.push([w.x, y - self.t, w.y]);
            }
        }
        pts
    }
}

/// The parts of `[a0, a1]` left after removing each hole `(h0, h1)`.
fn minus(span: (f32, f32), holes: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut parts = vec![span];
    for &(h0, h1) in holes {
        parts = parts
            .into_iter()
            .flat_map(|(a, b)| {
                let mut kept = Vec::new();
                if h0 > a {
                    kept.push((a, h0.min(b)));
                }
                if h1 < b {
                    kept.push((h1.max(a), b));
                }
                kept
            })
            .filter(|(a, b)| b > a)
            .collect();
    }
    parts
}

/// The walk route from the street, down the kiosk shaft, through the ticket hall and the stair,
/// to the platform centre. Points are world XYZ.
pub fn walk_path(st: &SubwayStation) -> Vec<Vec3> {
    let data = &st.layout;
    let (sizes, plan) = (data.sizes, data.plan);
    let (g, h, p) = (st.ground_y, st.hall_floor_y, st.platform_floor_y);
    let kiosk = plan.kiosk_centres_m[0];
    let kx = kiosk[0];
    let kz0 = kiosk[1] - sizes.kiosk_m[1] * 0.5;
    let kz1 = kiosk[1] + sizes.kiosk_m[1] * 0.5;
    let hall_z0 = plan.hall_centre_m[1] - sizes.hall_m[1] * 0.5;
    let platform_z1 = plan.platform_centre_m[1] + sizes.platform_m[1] * 0.5;
    let local = [
        (Vec2::new(kx, kz1 + STREET_STEP_M), g),
        (Vec2::new(kx, kz1), g),
        (Vec2::new(kx, kz0), h),
        (Vec2::new(plan.hall_centre_m[0], hall_z0), h),
        (Vec2::new(plan.hall_centre_m[0], platform_z1), p),
        (Vec2::from(plan.platform_centre_m), p),
    ];
    local
        .into_iter()
        .map(|(l, y)| {
            let w = st.to_world(l);
            Vec3::new(w.x, y, w.y)
        })
        .collect()
}

// new: DECISIONS 2026-11-28 (R46a-07 shell: a 0.9 m pillar set against its wall, half its width)
const PILLAR_OFFSET_M: f32 = 0.45;
// new: DECISIONS 2026-11-28 (R46a-07 hall pillar spots, x from the hall centre)
const HALL_PILLAR_X_M: [f32; 2] = [-7.0, 7.0];
// new: DECISIONS 2026-11-28 (R46a-07 platform pillar spots, x from the platform centre)
const PLATFORM_PILLAR_X_M: [f32; 4] = [-20.0, -8.0, 8.0, 20.0];

/// Every pillar of one station, world XYZ with y on the floor: the two hall pillars first, then the
/// four platform pillars. The pillar models (`subway_props`) and their colliders share this list.
pub fn pillar_centres(st: &SubwayStation) -> Vec<Vec3> {
    let data = &st.layout;
    let (plan, sizes) = (data.plan, data.sizes);
    let (h, p) = (st.hall_floor_y, st.platform_floor_y);
    let hall = Vec2::from(plan.hall_centre_m);
    let plat = Vec2::from(plan.platform_centre_m);
    let hz0 = hall.y - sizes.hall_m[1] * 0.5;
    let plat_z1 = plat.y + sizes.platform_m[1] * 0.5;
    let at = |local: Vec2, y: f32| {
        let w = st.to_world(local);
        Vec3::new(w.x, y, w.y)
    };
    let mut out: Vec<Vec3> =
        HALL_PILLAR_X_M.iter().map(|x| at(Vec2::new(hall.x + x, hz0 + PILLAR_OFFSET_M), h)).collect();
    out.extend(PLATFORM_PILLAR_X_M.iter().map(|x| at(Vec2::new(plat.x + x, plat_z1 - PILLAR_OFFSET_M), p)));
    out
}

/// One solid box per pillar (same order as `pillar_centres`): 8 world corners, a square footprint of
/// `pillar.width_m` centred on the pillar, from its floor up to `pillar.height_m` (`subway.json`).
pub fn pillar_colliders(st: &SubwayStation) -> Vec<Vec<[f32; 3]>> {
    let half = st.layout.pillar.width_m * 0.5;
    let top = st.layout.pillar.height_m;
    pillar_centres(st)
        .into_iter()
        .map(|c| {
            let mut pts = Vec::with_capacity(8); // new: DECISIONS 2026-11-28 (8 corners of a box)
            for (x, z) in [(c.x - half, c.z - half), (c.x + half, c.z - half), (c.x + half, c.z + half), (c.x - half, c.z + half)] {
                pts.push([x, c.y, z]);
                pts.push([x, c.y + top, z]);
            }
            pts
        })
        .collect()
}

/// Slope of the step from `a` to `b` in degrees (0 when flat, 90 when vertical).
pub fn slope_deg(a: Vec3, b: Vec3) -> f32 {
    let run = Vec2::new(b.x - a.x, b.z - a.z).length();
    (b.y - a.y).abs().atan2(run).to_degrees()
}

#[cfg(test)]
mod pillar_tests {
    use super::*;
    use crate::metro::config::MetroConfig;
    use crate::metro::layout::MetroLayout;
    use crate::metro::place::MetroSite;
    use crate::metro::subway::subway_stations;
    use crate::metro::subway_props::station_pieces;

    /// Capsule radius of the player (`physics/src/mover.rs`).
    const WALKER_RADIUS_M: f32 = 0.35;

    fn stations() -> Vec<SubwayStation> {
        let cfg = MetroConfig::load_from_file(paths::repo_path("data/metro.json"))
            .expect("data/metro.json must load");
        let site = MetroSite {
            key: cfg.key.clone(),
            name: cfg.name.clone(),
            center: Vec2::new(6000.0, 0.0),
            yaw: 0.3,
            half_size: cfg.size_blocks as f32 * cfg.block_size * 0.5,
            ground_y: 12.0,
        };
        subway_stations(&MetroLayout::generate(site, &cfg))
    }

    /// Distance in XZ from `p` to the segment `a`-`b`.
    fn segment_dist_xz(a: Vec3, b: Vec3, p: Vec3) -> f32 {
        let (a, b, p) = (Vec2::new(a.x, a.z), Vec2::new(b.x, b.z), Vec2::new(p.x, p.z));
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
        (a + ab * t - p).length()
    }

    #[test]
    fn three_stations_give_eighteen_pillar_boxes() {
        let st = stations();
        assert_eq!(st.len(), 3);
        let total: usize = st.iter().map(|s| pillar_colliders(s).len()).sum();
        assert_eq!(total, 18);
    }

    #[test]
    fn boxes_match_the_centres_and_the_model_pieces() {
        for st in stations() {
            let centres = pillar_centres(&st);
            assert_eq!(centres.len(), 6, "{}", st.id);
            assert_eq!(pillar_colliders(&st).len(), 6);
            let models: Vec<Vec3> = station_pieces(&st, [false, false])
                .into_iter()
                .filter(|(m, _, _)| *m == "subway_pillar")
                .map(|(_, p, _)| p)
                .collect();
            assert_eq!(models.len(), 6, "{} model count", st.id);
            for c in &centres {
                assert!(models.iter().any(|m| (*m - *c).length() < 1e-3), "{} no model at {c:?}", st.id);
            }
        }
    }

    #[test]
    fn each_box_has_the_pillar_size_and_sits_on_its_floor() {
        for st in stations() {
            let (w, h) = (st.layout.pillar.width_m, st.layout.pillar.height_m);
            for (i, (pts, c)) in pillar_colliders(&st).iter().zip(pillar_centres(&st)).enumerate() {
                assert_eq!(pts.len(), 8);
                let min = pts.iter().fold([f32::MAX; 3], |m, p| [0, 1, 2].map(|k| m[k].min(p[k])));
                let max = pts.iter().fold([f32::MIN; 3], |m, p| [0, 1, 2].map(|k| m[k].max(p[k])));
                assert!((max[0] - min[0] - w).abs() < 1e-4, "{} box {i} width", st.id);
                assert!((max[2] - min[2] - w).abs() < 1e-4, "{} box {i} depth", st.id);
                assert!((max[1] - min[1] - h).abs() < 1e-4, "{} box {i} height", st.id);
                assert!(((min[0] + max[0]) * 0.5 - c.x).abs() < 1e-4, "{} box {i} x", st.id);
                assert!(((min[2] + max[2]) * 0.5 - c.z).abs() < 1e-4, "{} box {i} z", st.id);
                assert!((min[1] - c.y).abs() < 1e-4, "{} box {i} floor", st.id);
            }
        }
    }

    #[test]
    fn hall_pillars_stand_on_the_hall_floor_and_platform_ones_on_the_platform() {
        for st in stations() {
            let centres = pillar_centres(&st);
            assert!(centres[..2].iter().all(|c| c.y == st.hall_floor_y), "{} hall", st.id);
            assert!(centres[2..].iter().all(|c| c.y == st.platform_floor_y), "{} platform", st.id);
        }
    }

    #[test]
    fn no_pillar_box_touches_the_walk_route() {
        for st in stations() {
            let half = st.layout.pillar.width_m * 0.5;
            let path = walk_path(&st);
            for c in pillar_centres(&st) {
                for seg in path.windows(2) {
                    let d = segment_dist_xz(seg[0], seg[1], c);
                    assert!(d >= half + WALKER_RADIUS_M, "{} pillar {c:?} is {d} m from the route", st.id);
                }
            }
        }
    }
}
