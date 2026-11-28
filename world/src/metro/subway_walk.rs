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

/// Slope of the step from `a` to `b` in degrees (0 when flat, 90 when vertical).
pub fn slope_deg(a: Vec3, b: Vec3) -> f32 {
    let run = Vec2::new(b.x - a.x, b.z - a.z).length();
    (b.y - a.y).abs().atan2(run).to_degrees()
}
