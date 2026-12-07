use std::path::PathBuf;

use glam::Vec3;

use crate::app::state::WorldState;
use crate::props;

use super::stats::{
    bench_compute_output, bench_should_stop, bench_step_summary, median_u64, write_bench_json,
};
use super::types::BenchStepResult;

pub struct BenchState {
    pub output_path: PathBuf,
    pub step: usize,
    pub step_time: f32,
    pub copies: usize,
    pub step_samples: Vec<f64>,
    pub step_triangles: Vec<u64>,
    pub step_shadow_triangles: Vec<u64>,
    pub step_draw_calls: Vec<u64>,
    pub results: Vec<BenchStepResult>,
    pub fixed_camera: Option<engine::render::Camera>,
    pub fixed_player_pos: Option<Vec3>,
    pub placed_instances: Vec<props::Placed>,
}

impl BenchState {
    pub fn new(output_path: PathBuf) -> Self {
        Self {
            output_path,
            step: 0,
            step_time: 0.0,
            copies: 50,
            step_samples: Vec::new(),
            step_triangles: Vec::new(),
            step_shadow_triangles: Vec::new(),
            step_draw_calls: Vec::new(),
            results: Vec::new(),
            fixed_camera: None,
            fixed_player_pos: None,
            placed_instances: Vec::new(),
        }
    }

    pub fn init_fixed(&mut self, camera: engine::render::Camera, player_pos: Vec3) {
        self.fixed_camera = Some(camera);
        self.fixed_player_pos = Some(player_pos);
    }

    pub fn update_instances(
        &mut self,
        gpu: &engine::Gpu,
        library: &mut props::PropLibrary,
        pack: Option<&pack::ModelPack>,
        world: &WorldState,
    ) {
        if self.placed_instances.len() == self.copies {
            return;
        }
        let Some(pack) = pack else { return };
        let Some(cam) = self.fixed_camera else { return };

        let fwd_3d = cam.forward();
        let fwd = Vec3::new(fwd_3d.x, 0.0, fwd_3d.z).normalize_or(Vec3::NEG_Z);
        let right = fwd.cross(Vec3::Y).normalize_or(Vec3::X);

        const BENCH_MODELS: &[(&str, bool)] = &[
            ("tree_pine_01", false),
            ("tree_oak_big", false),
            ("tree_birch", false),
            ("shed", true),
            ("human_player", false),
            ("car_hatchback_red", false),
        ];

        let mut slots = Vec::new();
        for (name, is_building) in BENCH_MODELS {
            if let Some(slot) = library.get(&gpu.device, pack, name, *is_building) {
                slots.push(slot);
            }
        }
        if slots.is_empty() {
            return;
        }

        self.placed_instances.clear();
        self.placed_instances.reserve(self.copies);

        let n = self.copies;
        let rows = ((n as f32).sqrt().round() as usize).max(1);
        let cols = n.div_ceil(rows);

        for i in 0..n {
            let r = i / cols;
            let c = i % cols;
            let depth_t = if rows > 1 { r as f32 / (rows - 1) as f32 } else { 0.5 };
            let dist = 15.0 + (140.0 - 15.0) * depth_t;

            let half_w = dist * 0.40;
            let lat_t = if cols > 1 { (c as f32 / (cols - 1) as f32) * 2.0 - 1.0 } else { 0.0 };
            let lat = half_w * lat_t;

            let pos_xz = cam.position + fwd * dist + right * lat;
            let y = world.height(pos_xz.x, pos_xz.z);
            let pos = Vec3::new(pos_xz.x, y, pos_xz.z);

            let slot = slots[i % slots.len()];
            let yaw = (i as f32) * 1.618;
            self.placed_instances.push(library.place(slot, pos, yaw, 1.0));
        }
    }

    pub fn step_frame(&mut self, dt: f32, counts: &engine::render::FrameCounts, quit: &mut bool) {
        if dt <= 0.0 {
            return;
        }
        self.step_time += dt;

        // Skip the first 0.5 s of each step for warmup
        if self.step_time >= 0.5 {
            let ms = dt as f64 * 1000.0;
            self.step_samples.push(ms);
            self.step_triangles.push(counts.triangles);
            self.step_shadow_triangles.push(counts.shadow_triangles);
            self.step_draw_calls.push(counts.draws as u64);
        }

        // Each step lasts 3.0 s
        if self.step_time >= 3.0 {
            let triangles = median_u64(&self.step_triangles);
            let shadow_triangles = median_u64(&self.step_shadow_triangles);
            let draw_calls = median_u64(&self.step_draw_calls);

            let res = bench_step_summary(
                self.step,
                self.copies,
                std::mem::take(&mut self.step_samples),
                triangles,
                shadow_triangles,
                draw_calls,
            );

            println!(
                "BENCH step={:>2} copies={:>5} tris={:>8} shadowTris={:>8} draws={:>4} medianMs={:>6.2} p95Ms={:>6.2}",
                res.step, res.copies, res.triangles, res.shadow_triangles, res.draw_calls, res.median_frame_ms, res.p95_frame_ms
            );

            self.results.push(res);
            self.step_triangles.clear();
            self.step_shadow_triangles.clear();
            self.step_draw_calls.clear();

            if bench_should_stop(&self.results, 12, 16.7) {
                let output = bench_compute_output(self.results.clone());
                println!(
                    "BENCH COMPLETE: trianglesAt60={} trianglesAt30={} (extrapolated={})",
                    output.triangles_at_60, output.triangles_at_30, output.extrapolated
                );
                write_bench_json(&self.output_path, &output);
                *quit = true;
            } else {
                self.step += 1;
                self.step_time = 0.0;
                self.copies *= 2;
            }
        }
    }
}
