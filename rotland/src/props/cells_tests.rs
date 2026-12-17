//! Tests for the prop cell grid: covering boxes and the grid-vs-brute-force draw equality.

use engine::render::Camera;
use glam::{Mat4, Vec3};

use super::*;

const SAME: LodScale = LodScale { range: 1.0, detail: 1.0 };

struct FakeModel {
    radius: f32,
    max_range_sq: f32,
    fade_band: f32,
    ends: Vec<f32>,
    casts_shadow: bool,
    is_small_prop: bool,
    shadow_lod0_only: bool,
    sways: bool,
}

struct FakeMetrics(Vec<FakeModel>);

impl CullMetrics for FakeMetrics {
    fn radius(&self, model: usize) -> f32 {
        self.0[model].radius
    }
    fn max_range_sq(&self, model: usize) -> f32 {
        self.0[model].max_range_sq
    }
    fn fade_band(&self, model: usize) -> f32 {
        self.0[model].fade_band
    }
    fn ends(&self, model: usize) -> &[f32] {
        &self.0[model].ends
    }
    fn lod_count(&self, model: usize) -> usize {
        self.0[model].ends.len()
    }
    fn casts_shadow(&self, model: usize) -> bool {
        self.0[model].casts_shadow
    }
    fn is_small_prop(&self, model: usize) -> bool {
        self.0[model].is_small_prop
    }
    fn shadow_lod0_only(&self, model: usize) -> bool {
        self.0[model].shadow_lod0_only
    }
    fn sways(&self, model: usize) -> bool {
        self.0[model].sways
    }
}

fn model(radius: f32, max_range: f32) -> FakeModel {
    FakeModel {
        radius,
        max_range_sq: max_range * max_range,
        fade_band: 10.0,
        ends: vec![max_range * 0.5, max_range],
        casts_shadow: true,
        is_small_prop: false,
        shadow_lod0_only: false,
        sways: false,
    }
}

fn at(x: f32, z: f32, model: usize) -> Placed {
    Placed { model, matrix: Mat4::IDENTITY, centre: Vec3::new(x, 2.0, z) }
}

#[test]
fn cell_box_covers_members_and_keeps_max_range() {
    let metrics = FakeMetrics(vec![model(1.0, 50.0), model(3.0, 120.0)]);
    // 16 m cells: (0,0) holds 1 m and 12 m, (3,0) holds 60 m.
    let placed = vec![at(1.0, 1.0, 0), at(12.0, 12.0, 1), at(60.0, 1.0, 0)];
    let cells = PropCells::build(&placed, &metrics, 16.0);
    assert_eq!(cells.cells.len(), 2);
    let mut seen = 0;
    for cell in &cells.cells {
        let members = &cells.indices[cell.start..cell.start + cell.len];
        seen += members.len();
        for &i in members {
            let p = &placed[i as usize];
            let r = Vec3::splat(metrics.radius(p.model));
            assert!(cell.min.x <= (p.centre - r).x && cell.min.y <= (p.centre - r).y && cell.min.z <= (p.centre - r).z);
            assert!(cell.max.x >= (p.centre + r).x && cell.max.y >= (p.centre + r).y && cell.max.z >= (p.centre + r).z);
            assert!(cell.max_range_sq >= metrics.max_range_sq(p.model));
        }
    }
    assert_eq!(seen, placed.len(), "every placed model is in exactly one cell");
    assert!(cells.cells.iter().any(|c| c.max_range_sq == 120.0 * 120.0));
}

#[test]
fn empty_placed_gives_no_cells() {
    let metrics = FakeMetrics(vec![model(1.0, 50.0)]);
    let cells = PropCells::build(&[], &metrics, 16.0);
    assert!(cells.cells.is_empty());
    assert!(cells.indices.is_empty());
}

/// A small deterministic xorshift, so the random test is the same every run.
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
    fn chance(&mut self) -> bool {
        self.next() & 1 == 1
    }
}

fn random_metrics(rng: &mut Rng) -> FakeMetrics {
    let n = 1 + rng.below(5);
    let models = (0..n)
        .map(|_| {
            let max_range = rng.range(15.0, 180.0);
            let lod_count = 1 + rng.below(3);
            let ends = (1..=lod_count)
                .map(|k| max_range * k as f32 / lod_count as f32)
                .collect();
            FakeModel {
                radius: rng.range(0.2, 4.0),
                max_range_sq: max_range * max_range,
                fade_band: if rng.chance() { 10.0 } else { 0.0 },
                ends,
                casts_shadow: rng.chance(),
                is_small_prop: rng.chance(),
                shadow_lod0_only: rng.chance(),
                sways: rng.chance(),
            }
        })
        .collect();
    FakeMetrics(models)
}

fn random_camera(rng: &mut Rng) -> Camera {
    Camera {
        position: Vec3::new(rng.range(-60.0, 60.0), rng.range(-5.0, 20.0), rng.range(-60.0, 60.0)),
        yaw: rng.range(-std::f32::consts::PI, std::f32::consts::PI),
        pitch: rng.range(-1.3, 1.3),
        ..Default::default()
    }
}

/// One drawn instance, tagged with the placed index so the two runs can be sorted and compared.
#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Rec {
    index: u32,
    shadow: bool,
    slot: usize,
    fade_bits: u32,
    complementary: bool,
}

fn push_records(d: &ObjectDraw, index: u32, out: &mut Vec<Rec>) {
    for &(lod, fade, complementary) in &d.main[..d.main_len] {
        out.push(Rec { index, shadow: false, slot: lod, fade_bits: fade.to_bits(), complementary });
    }
    if let Some(slot) = d.shadow {
        out.push(Rec { index, shadow: true, slot, fade_bits: 0, complementary: false });
    }
}

#[test]
fn grid_output_equals_brute_force() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    for trial in 0..40 {
        let metrics = random_metrics(&mut rng);
        let count = 1 + rng.below(80);
        let placed: Vec<Placed> = (0..count)
            .map(|_| {
                let model = rng.below(metrics.0.len());
                Placed {
                    model,
                    matrix: Mat4::IDENTITY,
                    centre: Vec3::new(rng.range(-40.0, 40.0), rng.range(-2.0, 6.0), rng.range(-40.0, 40.0)),
                }
            })
            .collect();
        let camera = random_camera(&mut rng);
        let frustum = Frustum::from_view_proj(&camera.view_proj(16.0 / 9.0));
        let sun = rng.chance().then(|| {
            let light = random_camera(&mut rng);
            Frustum::from_view_proj(&light.view_proj(1.0))
        });
        let shadow_distance = rng.range(10.0, 80.0);
        let cell_size = [8.0, 16.0, 32.0][rng.below(3)];
        let cells = PropCells::build(&placed, &metrics, cell_size);

        let mut brute = Vec::new();
        for (i, p) in placed.iter().enumerate() {
            if let Some(d) = decide_object(p, &metrics, camera.position, &frustum, sun.as_ref(), shadow_distance, true, true, SAME) {
                push_records(&d, i as u32, &mut brute);
            }
        }

        let mut grid = Vec::new();
        for cell in &cells.cells {
            let (want_main, want_shadow) = cell_flags(cell, camera.position, &frustum, sun.as_ref(), shadow_distance, 1.0);
            if !want_main && !want_shadow {
                continue;
            }
            for &i in &cells.indices[cell.start..cell.start + cell.len] {
                if let Some(d) = decide_object(
                    &placed[i as usize],
                    &metrics,
                    camera.position,
                    &frustum,
                    sun.as_ref(),
                    shadow_distance,
                    want_main,
                    want_shadow,
                    SAME,
                ) {
                    push_records(&d, i, &mut grid);
                }
            }
        }

        brute.sort();
        grid.sort();
        assert_eq!(grid, brute, "trial {trial}: the cell grid must draw exactly what brute force draws");
    }
}

#[test]
fn lod_scale_two_matches_half_the_distance() {
    // Scale 2.0 at distance d must pick the same levels as scale 1.0 at d / 2 (V22-T3).
    let metrics = FakeMetrics(vec![FakeModel {
        radius: 1.0,
        max_range_sq: 120.0 * 120.0,
        fade_band: crate::props::lod::FADE,
        ends: vec![30.0, 120.0],
        casts_shadow: true,
        is_small_prop: false,
        shadow_lod0_only: false,
        sways: false,
    }]);
    let camera = Camera { position: Vec3::ZERO, yaw: 0.0, pitch: 0.0, ..Default::default() };
    let frustum = Frustum::from_view_proj(&camera.view_proj(1.0));
    for d in [5.0_f32, 20.0, 40.0, 59.0, 61.0, 90.0, 119.0, 130.0] {
        let placed = Placed { model: 0, matrix: Mat4::IDENTITY, centre: Vec3::new(0.0, 0.0, -d) };
        let half = Placed { model: 0, matrix: Mat4::IDENTITY, centre: Vec3::new(0.0, 0.0, -d / 2.0) };
        let scaled = decide_object(&placed, &metrics, Vec3::ZERO, &frustum, None, 10.0, true, false, LodScale { range: 2.0, detail: 2.0 });
        let plain = decide_object(&half, &metrics, Vec3::ZERO, &frustum, None, 10.0, true, false, SAME);
        assert_eq!(scaled.map(|o| (o.main, o.main_len)), plain.map(|o| (o.main, o.main_len)), "main at {d} m");
    }
}
