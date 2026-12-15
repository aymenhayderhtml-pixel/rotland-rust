//! Takes a bug snapshot when F10 is pressed or the scene asks for one (R72).
//!
//! The state and the last log lines are written at once; the picture follows on this frame
//! (`screenshot_request` in `main.rs` hands the engine the path).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use engine::{timing, Input};
use winit::keyboard::KeyCode;

use super::state::{ActorsState, PlaySide, SessionState};
use crate::bug_snapshot::{self, SnapshotConfig, SnapshotState};

/// The save folder the game writes into (the slots' base folder, or the default).
pub fn save_dir(session: &SessionState) -> std::path::PathBuf {
    session
        .slots
        .as_ref()
        .map(|s| s.base_dir.clone())
        .unwrap_or_else(save::default_base_dir)
}

/// Runs once per frame: writes a snapshot folder when F10 was pressed or the scene's time has come.
pub fn step(session: &mut SessionState, input: &Input, play: &PlaySide, actors: &ActorsState) {
    let scripted = session
        .snapshot_after_s
        .is_some_and(|t| !session.snapshot_taken && session.time >= t);
    // v3.1 T1: F10 does nothing while the note box is still waiting for its text
    if !((input.pressed(KeyCode::F10) && !bug_snapshot::note::is_open()) || scripted) {
        return;
    }
    if scripted {
        session.snapshot_taken = true;
    }
    let cfg = SnapshotConfig::load();
    let save_dir = save_dir(session);
    let save_copy = session
        .slots
        .as_ref()
        .and_then(|s| s.path_for(session.active_slot as usize).ok())
        .filter(|p| p.exists());
    let (position, yaw_deg) = actors.player_ctrl.as_ref().map_or(([0.0; 3], 0.0), |p| {
        ([p.position.x, p.position.y, p.position.z], p.yaw.to_degrees())
    });
    let taken_at_unix = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let state = SnapshotState {
        taken_at_unix,
        scene: session.scene.clone(),
        fps: timing::fps(),
        position,
        yaw_deg,
        hour: play.hour,
        sim_seconds: session.time,
        active_slot: session.active_slot,
        event_seconds: cfg.events_seconds,
        note: if scripted { "scene asked for it" } else { "F10 pressed" }.to_string(),
    };
    let events = bug_snapshot::events::recent_now(Duration::from_secs_f32(cfg.events_seconds));
    match bug_snapshot::write_snapshot(&save_dir, &state, &events, save_copy) {
        Ok(dir) => {
            log::info!("bug snapshot saved to {}", dir.display());
            // v3.1 T1: a one-line summary for tools/triage.sh (inside is not tracked yet: shows `-`)
            let at = actors.player_ctrl.as_ref().map_or(glam::Vec3::ZERO, |p| p.position);
            let territory = crate::rot_adapt_play::territory_at(&play.region_play, at);
            let line = bug_snapshot::folder::summary_line(
                position,
                &territory,
                "",
                play.hour,
                timing::fps(),
                bug_snapshot::folder::count_errors(&events),
            );
            if let Err(e) = bug_snapshot::folder::write_summary(&dir, &line) {
                log::warn!("bug snapshot summary failed: {e}");
            }
            if !scripted {
                bug_snapshot::note::open(dir.clone());
            }
            session.snapshot_picture = Some(dir.join("picture.png"));
        }
        Err(e) => log::warn!("bug snapshot failed: {e}"),
    }
}
