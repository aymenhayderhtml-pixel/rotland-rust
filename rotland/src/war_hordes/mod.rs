//! V3 W5: distant marching horde columns rendered with the far-LOD walker mesh.

use game::region::RegionEvent;
use glam::{Vec2, Vec3};

pub mod config;
pub mod path;

use config::WarHordesConfig;
use path::HordeMarch;
pub use path::FarStandin;

/// Tracks active `HordeMoved` marches fed from `RegionPlay::advance`.
#[derive(Debug, Default, Clone)]
pub struct WarHordesState {
    marches: Vec<HordeMarch>,
}

impl WarHordesState {
    /// Records `HordeMoved` events from a daily region tick on `day`.
    pub fn on_event(&mut self, day: i32, ev: &RegionEvent) {
        if let RegionEvent::HordeMoved { from, to, size } = ev {
            self.marches.push(HordeMarch {
                from: from.clone(),
                to: to.clone(),
                size: *size,
                start_day: day,
            });
        }
    }

    /// Drops marches whose 1-day walk has completed by `current_day`.
    pub fn prune(&mut self, current_day: i32) {
        let now_f = path::day_progress(current_day, 0.0);
        let march_days = WarHordesConfig::cached().march_days;
        self.marches
            .retain(|m| path::march_progress(m.start_day, now_f, march_days).is_some());
    }

    /// Clears active marches (when loading a different save).
    pub fn clear(&mut self) {
        self.marches.clear();
    }
}

/// Collects all visible far-zombie stand-ins for active `HordeMoved` marches and nearby big hordes.
pub fn collect_standins(
    region: &crate::region_play::RegionPlay,
    day: i32,
    hour: f32,
    player: Vec3,
    terrain_height: &dyn Fn(f32, f32) -> f32,
) -> Vec<FarStandin> {
    let Some(region_cfg) = region.cfg.as_ref() else {
        return Vec::new();
    };
    let cfg = WarHordesConfig::cached();
    let now_day_f = path::day_progress(day, hour);
    let player_xz = Vec2::new(player.x, player.z);
    let columns = path::collect_columns(
        &region.war_hordes.marches,
        region_cfg,
        &region.state,
        now_day_f,
        player_xz,
        cfg,
    );
    let mut out = Vec::new();
    for col in &columns {
        path::layout_column(col, player_xz, cfg, terrain_height, &mut out);
    }
    out
}
