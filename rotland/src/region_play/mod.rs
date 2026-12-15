//! V3 W1: region play wiring. Loads `data/region.json`, ticks the living region once per game
//! day and draws a small territory view (F7). Rules live in `game::region`.

use engine::egui;
use game::region::{RegionConfig, RegionEvent, RegionState};

/// At most this many region days are ticked in one frame (sleeping can skip days).
pub const MAX_DAYS_PER_FRAME: i32 = 30; // new: DECISIONS 2026-12-15 (cap per frame so a big sleep stays cheap)

#[derive(Default)]
pub struct RegionPlay {
    pub cfg: Option<RegionConfig>,
    pub state: RegionState,
    pub last_day: i32,
    pub view_open: bool,
}

impl RegionPlay {
    /// Loads `data/region.json`; on error logs a warning and leaves `cfg = None` (game runs as before).
    pub fn new(seed: u64, clock_day: i32) -> Self {
        let last_day = clock_day.max(1);
        match RegionConfig::from_repo() {
            Ok(cfg) => {
                let state = RegionState::new(&cfg, seed);
                Self {
                    cfg: Some(cfg),
                    state,
                    last_day,
                    view_open: false,
                }
            }
            Err(e) => {
                log::warn!("data/region.json not loaded, region rules off: {e}");
                Self {
                    cfg: None,
                    state: RegionState::default(),
                    last_day,
                    view_open: false,
                }
            }
        }
    }

    /// Restores the saved region state (old saves have no key: starts fresh through `from_save`).
    pub fn restore(&mut self, saved: Option<&serde_json::Value>, seed: u64, clock_day: i32) {
        let empty = serde_json::Value::Null;
        if let Some(cfg) = self.cfg.as_ref() {
            self.state = RegionState::from_save(cfg, saved.unwrap_or(&empty), seed);
        } else {
            self.state = RegionState::default();
        }
        self.last_day = clock_day.max(1);
    }

    /// Ticks once per passed game day (capped per frame) and sends each event as a line.
    pub fn advance(&mut self, now_day: i32, mut on_line: impl FnMut(String)) {
        if now_day < self.last_day {
            self.last_day = now_day;
            return;
        }
        let days = days_to_tick(self.last_day, now_day, MAX_DAYS_PER_FRAME);
        if days == 0 {
            return;
        }
        let Some(cfg) = self.cfg.as_ref() else {
            self.last_day = now_day;
            return;
        };
        for _ in 0..days {
            for ev in self.state.tick_day(cfg) {
                if let Some(line) = event_line(cfg, &ev) {
                    on_line(line);
                }
            }
        }
        // When capped, the remaining days catch up on later frames.
        self.last_day += days;
    }

    /// Save value stored under `REGION_SAVE_ID` in `systems.extra`.
    pub fn save_value(&self) -> serde_json::Value {
        self.state.to_save()
    }
}

/// How many days to tick to catch up from `last` to `now`, at most `cap`.
pub fn days_to_tick(last: i32, now: i32, cap: i32) -> i32 {
    if now <= last || cap <= 0 {
        return 0;
    }
    (now - last).min(cap)
}

fn place_name(cfg: &RegionConfig, id: &str) -> String {
    cfg.territory(id)
        .map(|d| d.name.clone())
        .unwrap_or_else(|| id.to_string())
}

#[allow(unreachable_patterns)] // W1-LOGIC may add event kinds later
fn event_line(cfg: &RegionConfig, ev: &RegionEvent) -> Option<String> {
    match ev {
        RegionEvent::OwnerChanged {
            territory,
            from,
            to,
        } => {
            let name = place_name(cfg, territory);
            Some(format!("{name}: owner {from} -> {to}"))
        }
        RegionEvent::Overrun { territory } => {
            Some(format!("{} fell to the dead", place_name(cfg, territory)))
        }
        RegionEvent::HordeMoved { from, to, size } => Some(format!(
            "Horde ({size:.0}) moved from {} to {}",
            place_name(cfg, from),
            place_name(cfg, to)
        )),
        _ => None,
    }
}

/// Draws the small "Region: <name> - <owner>" line and, when open, the territory list on the left.
pub fn draw_hud(ctx: &egui::Context, region: &RegionPlay, x: f32, z: f32) {
    if !region.view_open {
        return;
    }
    let Some(cfg) = region.cfg.as_ref() else {
        return;
    };
    let current = region
        .state
        .territory_at(cfg, x, z)
        .map(|t| format!("Region: {} - {}", place_name(cfg, &t.id), t.owner))
        .unwrap_or_else(|| "Region: wild - none".to_string());
    let scale = (ctx.content_rect().height() / 720.0).clamp(0.75, 2.0);
    egui::Area::new(egui::Id::unique("rotland_region_view"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::LEFT_TOP, egui::vec2(16.0 * scale, 74.0 * scale))
        .interactable(false)
        .show(ctx, |ui| {
            ui.label(
                egui::RichText::new(current)
                    .size(15.0 * scale)
                    .color(egui::Color32::from_rgb(214, 232, 190)),
            );
            for t in &region.state.territories {
                let name = place_name(cfg, &t.id);
                let threat = (t.threat.clamp(0.0, 1.0) * 100.0).round() as i32;
                ui.label(
                    egui::RichText::new(format!(
                        "{name} - {} | threat {threat}% | horde {:.0}",
                        t.owner, t.horde
                    ))
                    .size(13.0 * scale)
                    .color(egui::Color32::from_rgb(200, 204, 196)),
                );
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_to_tick_counts_clamps_and_caps() {
        assert_eq!(days_to_tick(1, 4, 30), 3);
        assert_eq!(days_to_tick(5, 5, 30), 0);
        assert_eq!(days_to_tick(5, 2, 30), 0);
        assert_eq!(days_to_tick(0, 100, 30), 30);
        assert_eq!(days_to_tick(0, 100, 0), 0);
        assert_eq!(days_to_tick(0, 100, -1), 0);
    }
}
