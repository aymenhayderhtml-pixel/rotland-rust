//! V3 W5-SMOKE: tall distant smoke columns over fallen, raided, or contested territories.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use game::region::RegionEvent;
use glam::Vec3;
use world::WorldGenerator;

use crate::particle_fx::ParticleFx;
use crate::region_play::RegionPlay;

mod columns;
mod config;
mod plume;

#[derive(Default)]
struct SmokeTracker {
    last_day: i32,
    event_days: HashMap<String, i32>,
}

static TRACKER: OnceLock<Mutex<SmokeTracker>> = OnceLock::new();

fn tracker() -> &'static Mutex<SmokeTracker> {
    TRACKER.get_or_init(|| Mutex::new(SmokeTracker::default()))
}

/// Save key for the recent event days (`systems.extra`).
pub const SAVE_KEY: &str = "war_smoke_event_days";

/// Save value: the latest event day of each territory (`{ "<territory>": day }`).
pub fn save_value() -> serde_json::Value {
    let Ok(guard) = tracker().lock() else {
        return serde_json::json!({});
    };
    serde_json::to_value(&guard.event_days).unwrap_or_else(|_| serde_json::json!({}))
}

/// Restores the event days. An old save has no key: no smoke until new events happen.
pub fn restore(saved: Option<&serde_json::Value>) {
    let days: HashMap<String, i32> = saved
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default();
    let Ok(mut guard) = tracker().lock() else { return };
    guard.event_days = days;
}

/// Records OwnerChanged, Overrun, and Raided region events from `RegionPlay::advance`.
pub fn on_event(day: i32, ev: &RegionEvent) {
    let Ok(mut guard) = tracker().lock() else { return };
    if day < guard.last_day {
        guard.event_days.clear();
    }
    guard.last_day = day;
    columns::record_event(&mut guard.event_days, day, ev);
}

/// Fills `ParticleFx`'s distant war-smoke buffers for the current frame.
pub fn fill_particle_fx(
    fx: &mut ParticleFx,
    region: &RegionPlay,
    world_gen: Option<&WorldGenerator>,
    hour: f32,
    time: f32,
    player: Vec3,
    suppressed: bool,
) {
    {
        let (alpha_out, add_out) = fx.war_buffers_mut();
        alpha_out.clear();
        add_out.clear();
    }
    if suppressed {
        return;
    }
    let Some(cfg) = region.cfg.as_ref() else { return };
    let smoke_cfg = config::config();
    let mut cols = {
        let Ok(mut guard) = tracker().lock() else { return };
        if region.state.day < guard.last_day {
            guard.event_days.clear();
        }
        guard.last_day = region.state.day;
        columns::prune_old(&mut guard.event_days, region.state.day, smoke_cfg.fade_days);
        columns::active_columns(cfg, &region.state, &guard.event_days, smoke_cfg)
    };
    if cols.is_empty() {
        return;
    }
    // Prioritize strong, closer columns when more territories smoke than `max_columns`.
    cols.sort_by(|a, b| {
        let sa = column_priority(a, player);
        let sb = column_priority(b, player);
        sb.total_cmp(&sa).then_with(|| a.id.cmp(&b.id))
    });
    let is_night = plume::is_night_hour(hour, smoke_cfg);
    let (alpha_out, add_out) = fx.war_buffers_mut();
    plume::build_vertices(
        &cols,
        smoke_cfg,
        time,
        is_night,
        |x, z| world_gen.map_or(0.0, |g| g.height(x, z)),
        alpha_out,
        add_out,
    );
}

fn column_priority(col: &columns::SmokeColumn, player: Vec3) -> f32 {
    let dx = col.center[0] - player.x;
    let dz = col.center[1] - player.z;
    let dist_km = (dx * dx + dz * dz).sqrt() * 0.001;
    col.strength / (1.0 + dist_km * 0.25)
}
