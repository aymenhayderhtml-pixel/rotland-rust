//! V10 P7 glue: runs the 60 s flythrough benchmark (scene flag `--bench-v10`). Feeds each frame to
//! `bench_v10::Recorder`, asks for a place switch at 15 s (New Halden core) and 45 s (mine hall),
//! spawns the 100-zombie horde at 30 s, then writes the stats and prints one summary line.

use std::path::{Path, PathBuf};

use glam::Vec3;

use crate::app::state::{ActorsState, SessionState, WorldState};
use crate::bench_v10::{self, Recorder, Section};

/// The FPS floor the run is judged against (AGENTS.md: 20 FPS average).
pub const FPS_FLOOR: f64 = 20.0;
/// Zombies spawned around the camera when the horde section starts.
const HORDE_SIZE: usize = 100;

/// A place switch the render pass applies (it needs the GPU, the update pass does not have it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Travel {
    pub metro: Option<&'static str>,
    pub mine: Option<&'static str>,
}

/// State of one bench run, kept on the session.
#[derive(Debug)]
pub struct V10Run {
    out_dir: PathBuf,
    t: f32,
    rec: Recorder,
    last: Option<Section>,
    pending: Option<Travel>,
    done: bool,
}

impl V10Run {
    /// A new run that writes its stats into `out_dir`.
    pub fn new(out_dir: PathBuf) -> Self {
        Self { out_dir, t: 0.0, rec: Recorder::default(), last: None, pending: None, done: false }
    }
}

/// The folder for the stats: the folder of the engine's `--stats` path, or the current folder.
pub fn out_dir_from_stats(stats_arg: Option<&str>) -> PathBuf {
    stats_arg
        .map(PathBuf::from)
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| PathBuf::from("."))
}

/// The place a section starts in. Forest is the scene's own start place.
fn travel_for(section: Section) -> Option<Travel> {
    match section {
        Section::City => Some(Travel { metro: Some("core"), mine: None }),
        Section::Mine => Some(Travel { metro: None, mine: Some("hall") }),
        Section::Forest | Section::Horde => None,
    }
}

/// Takes the place switch waiting for the render pass, if any.
pub fn take_travel(session: &mut SessionState) -> Option<Travel> {
    session.bench_v10.as_mut()?.pending.take()
}

/// Once per frame (update pass): records the frame, starts each section, ends the run at 60 s.
pub fn step(dt: f32, session: &mut SessionState, actors: &mut ActorsState, world: &WorldState) {
    let Some(run) = session.bench_v10.as_mut() else {
        return;
    };
    if run.done {
        return;
    }
    run.rec.push(run.t, dt);
    run.t += dt;
    let mut finished = false;
    match bench_v10::section_at(run.t) {
        Some(section) if run.last != Some(section) => {
            run.last = Some(section);
            run.pending = travel_for(section);
            if section == Section::Horde {
                spawn_horde(actors, world);
            }
        }
        Some(_) => {}
        None => {
            run.done = true;
            finished = true;
        }
    }
    if finished {
        finish(session);
    }
}

/// Spawns the horde on a ring 8 to 20 m around the camera (the existing walker kind).
fn spawn_horde(actors: &mut ActorsState, world: &WorldState) {
    let center: Vec3 = actors.player;
    if let Some(z) = actors.zombies.as_mut() {
        z.spawn_ring("walker", center, HORDE_SIZE, 8.0, 20.0, &world.physics);
    }
}

/// Writes the stats file, prints the one summary line and asks the engine to quit.
fn finish(session: &mut SessionState) {
    let Some(run) = session.bench_v10.as_ref() else {
        return;
    };
    let report = run.rec.report(FPS_FLOOR);
    match bench_v10::write_stats(&run.out_dir, &report) {
        Ok(path) => println!("BENCH_V10 stats {}", path.display()),
        Err(e) => log::warn!("bench_v10: {e}"),
    }
    let fps = |i: usize| report.sections.get(i).map_or(0.0, |s| s.avg_fps);
    let mark = if report.pass { "PASS" } else { "FAIL" };
    println!(
        "BENCH_V10 forest={:.1} city={:.1} horde={:.1} mine={:.1} avg={:.1} {mark}",
        fps(0),
        fps(1),
        fps(2),
        fps(3),
        report.avg_fps
    );
    println!("BENCH_V10 {}", bench_v10::summary_line(&report));
    session.quit = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn city_and_mine_switch_places_and_horde_does_not() {
        assert_eq!(travel_for(Section::City), Some(Travel { metro: Some("core"), mine: None }));
        assert_eq!(travel_for(Section::Mine), Some(Travel { metro: None, mine: Some("hall") }));
        assert_eq!(travel_for(Section::Horde), None);
        assert_eq!(travel_for(Section::Forest), None);
    }

    #[test]
    fn stats_go_next_to_the_engine_stats_file() {
        assert_eq!(out_dir_from_stats(Some("/tmp/out/bench_v10_engine.stats.json")), PathBuf::from("/tmp/out"));
        assert_eq!(out_dir_from_stats(None), PathBuf::from("."));
    }
}
