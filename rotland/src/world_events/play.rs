//! The world-event runtime: day clock, start banner and the mega-herd lure.

use glam::Vec2;
use game::world_events::{
    EventChange, EventEffects, WorldEventsConfig, WorldEventsState,
};
use rotland_ui::hud::world_event::WorldEventBannerInfo;

use crate::mega_herd_play::MegaHerdRuntime;

/// How long the banner takes to fade in and out (seconds).
const BANNER_FADE_IN_S: f32 = 0.4; // new: DECISIONS 2026-12-10
const BANNER_FADE_OUT_S: f32 = 0.8; // new: DECISIONS 2026-12-10

struct Banner {
    title: String,
    line: String,
    left: f32,
}

/// Runtime of the curveball events: the calendar, the banner timer and the data-loaded config.
pub struct WorldEventsPlay {
    state: WorldEventsState,
    banner: Option<Banner>,
    banner_seconds: f32,
}

impl WorldEventsPlay {
    /// Loads data/world_events.json and starts a fresh calendar for `seed`.
    pub fn new(seed: i32) -> Self {
        let config = WorldEventsConfig::from_repo().unwrap_or_else(|e| {
            log::warn!("data/world_events.json not loaded, no world events: {e}");
            WorldEventsConfig::default()
        });
        let banner_seconds = config.banner_seconds;
        Self {
            state: WorldEventsState::new(config, seed),
            banner: None,
            banner_seconds,
        }
    }

    /// What the running event changes (neutral when none runs).
    pub fn effects(&self) -> EventEffects {
        self.state.effects()
    }

    /// The short banner shown when an event starts (with its fade), if it is still up.
    pub fn banner(&self) -> Option<WorldEventBannerInfo> {
        let b = self.banner.as_ref()?;
        let left = b.left.max(0.0);
        let elapsed = (self.banner_seconds - left).max(0.0);
        let fade_in = (elapsed / BANNER_FADE_IN_S).clamp(0.0, 1.0);
        let fade_out = (left / BANNER_FADE_OUT_S).clamp(0.0, 1.0);
        Some(WorldEventBannerInfo {
            title: b.title.clone(),
            line: b.line.clone(),
            alpha: fade_in.min(fade_out),
        })
    }

    /// Once a frame: ticks the banner down and checks the day for a start or an end.
    /// Returns what changed, so the caller can write the message lines.
    pub fn step(&mut self, dt: f32, day: i32) -> Vec<EventChange> {
        if let Some(b) = self.banner.as_mut() {
            b.left -= dt.max(0.0);
        }
        if self.banner.as_ref().is_some_and(|b| b.left <= 0.0) {
            self.banner = None;
        }
        let changes = self.state.tick(day);
        for change in &changes {
            if let EventChange::Started(ev) = change {
                self.banner = Some(Banner {
                    title: ev.title.clone(),
                    line: ev.hud_text.clone(),
                    left: self.banner_seconds,
                });
            }
        }
        changes
    }

    /// The save value for `systems.extra["world_events"]`.
    pub fn to_save(&self) -> serde_json::Value {
        self.state.to_save()
    }

    /// Reads a saved value back (old saves have no key and keep the fresh calendar).
    pub fn restore_save(&mut self, value: &serde_json::Value) {
        if let Err(e) = self.state.from_save(value) {
            log::warn!("world events not loaded: {e}");
        }
    }
}

/// Sends the nearest mega herd toward the player and adds `extra` members to it.
/// Called once when a mega-herd event starts.
pub fn lure_mega_herd(runtime: &mut MegaHerdRuntime, player: Vec2, extra: u32) {
    let Some(mgr) = runtime.manager.as_mut() else {
        return;
    };
    let lure_seconds = mgr.config().noise_lure_duration_s;
    let Some(herd) = mgr
        .herds_mut()
        .iter_mut()
        .min_by(|a, b| {
            a.position
                .distance_squared(player)
                .total_cmp(&b.position.distance_squared(player))
        })
    else {
        return;
    };
    herd.lure_target = Some(player);
    herd.lure_timer = herd.lure_timer.max(lure_seconds);
    herd.virtual_reserve = herd.virtual_reserve.saturating_add(extra);
    log::info!(
        "mega herd {} lured to the player (+{extra})",
        herd.id
    );
}
