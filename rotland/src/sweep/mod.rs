//! `--sweep` (V3.1 T2): walks the world stop by stop, runs checks, writes a short text report.
//!
//! The walk runs in `step` once per frame; `main.rs` calls it and quits when `finished()`.
//! Pure parts (format, thresholds, config, stop list) are unit-tested in their own files.

pub(crate) mod checks;
mod config;
mod format;
mod stops;
mod thresholds;

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use glam::Vec3;

use crate::app::state::{ActorsState, PlaySide, WorldState};
use crate::props::PropLibrary;
use checks::Ctx;
use checks::stuck::Tracker;
use config::SweepConfig;
use stops::Stop;

static FINISHED: AtomicBool = AtomicBool::new(false);
static SWEEP: Mutex<Option<Sweep>> = Mutex::new(None);

struct Sweep {
    out: PathBuf,
    cfg: SweepConfig,
    stops: Vec<Stop>,
    started: bool,
    idx: usize,
    frames: u32,
    fps_sum: f32,
    fps_n: u32,
    arrived: Instant,
    lines: Vec<String>,
    stuck: Tracker,
}

/// `--sweep` (with `--sweep-out=<file>`): arms the walk. It starts once the world is loaded.
pub fn enable(out: &str) {
    let cfg = SweepConfig::load();
    let sweep = Sweep {
        out: PathBuf::from(out),
        cfg,
        stops: Vec::new(),
        started: false,
        idx: 0,
        frames: 0,
        fps_sum: 0.0,
        fps_n: 0,
        arrived: Instant::now(),
        lines: Vec::new(),
        stuck: Tracker::default(),
    };
    if let Ok(mut guard) = SWEEP.lock() {
        *guard = Some(sweep);
    }
}

/// True once the walk is over and the report is written: the game then quits.
pub fn finished() -> bool {
    FINISHED.load(Ordering::Relaxed)
}

/// Runs once per frame. Does nothing unless `enable` was called.
pub fn step(actors: &mut ActorsState, ws: &WorldState, play: &PlaySide, library: &PropLibrary) {
    if finished() {
        return;
    }
    let Ok(mut guard) = SWEEP.lock() else { return };
    let Some(sw) = guard.as_mut() else { return };
    if !sw.started {
        let Some(wgen) = ws.world_gen.as_ref() else { return };
        if actors.player_ctrl.is_none() {
            return;
        }
        sw.stops = stops::build(wgen);
        sw.started = true;
    }
    if sw.idx >= sw.stops.len() {
        finish(sw);
        return;
    }
    let stop = sw.stops[sw.idx].clone();
    if sw.frames == 0 {
        if let Some(p) = actors.player_ctrl.as_mut() {
            p.position = Vec3::new(stop.x, ws.height(stop.x, stop.z) + 0.1, stop.z);
            p.velocity = Vec3::ZERO;
        }
        sw.arrived = Instant::now();
        sw.fps_sum = 0.0;
        sw.fps_n = 0;
        sw.stuck.clear();
    }
    sw.frames += 1;
    for line in sw.stuck.track(actors) {
        sw.lines.push(format::problem_line(&stop.name, "stuck", &line));
    }
    // The first half of the wait is loading; FPS counts from the second half.
    if sw.frames > sw.cfg.wait_frames / 2 {
        let fps = engine::timing::fps();
        if fps > 0.0 {
            sw.fps_sum += fps;
            sw.fps_n += 1;
        }
    }
    if sw.frames < sw.cfg.wait_frames {
        return;
    }
    let ctx = Ctx {
        avg_fps: (sw.fps_n > 0).then(|| sw.fps_sum / sw.fps_n as f32),
        fps_floor: sw.cfg.fps_floor,
        since: sw.arrived.elapsed(),
        actors,
        play,
        world: ws,
        library,
    };
    for (check, details) in checks::run(&ctx) {
        for detail in details {
            sw.lines.push(format::problem_line(&stop.name, check, &detail));
        }
    }
    sw.idx += 1;
    sw.frames = 0;
    if sw.idx >= sw.stops.len() {
        finish(sw);
    }
}

fn finish(sw: &mut Sweep) {
    let count = sw.lines.len();
    let mut text = vec![format::header(sw.stops.len())];
    text.append(&mut sw.lines);
    text.push(format::count_line(count));
    if let Err(e) = std::fs::write(&sw.out, text.join("\n") + "\n") {
        log::warn!("sweep report not written to {}: {e}", sw.out.display());
    }
    println!("{}", format::count_line(count));
    log::info!("sweep done: {} stops, {count} problems", sw.stops.len());
    FINISHED.store(true, Ordering::Relaxed);
}
