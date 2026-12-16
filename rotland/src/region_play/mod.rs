//! V3 W1: region play wiring. Loads `data/region.json`, ticks the living region once per game
//! day and draws a small territory view (F7). Rules live in `game::region`.

use engine::egui;
use game::region::{RegionConfig, RegionEvent, RegionState};

mod view;
pub(crate) mod war_log;
pub(crate) mod link;
pub(crate) mod lords_play;

/// At most this many region days are ticked in one frame (sleeping can skip days).
pub const MAX_DAYS_PER_FRAME: i32 = 30; // new: DECISIONS 2026-12-15 (cap per frame so a big sleep stays cheap)

#[derive(Default)]
pub struct RegionPlay {
    pub cfg: Option<RegionConfig>,
    pub state: RegionState,
    pub last_day: i32,
    pub view_open: bool,
    pub ui: rotland_ui::region_ui::RegionUiState,
    pub(crate) war_log: war_log::WarLog,
    pub war_hordes: crate::war_hordes::WarHordesState,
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
                    ui: Default::default(),
                    war_log: Default::default(),
                    war_hordes: Default::default(),
                }
            }
            Err(e) => {
                log::warn!("data/region.json not loaded, region rules off: {e}");
                Self {
                    cfg: None,
                    state: RegionState::default(),
                    last_day,
                    view_open: false,
                    ui: Default::default(),
                    war_log: Default::default(),
                    war_hordes: Default::default(),
                }
            }
        }
    }

    /// Restores the saved region state (old saves have no key: starts fresh through `from_save`).
    pub fn restore(&mut self, saved: Option<&serde_json::Value>, seed: u64, clock_day: i32) {
        let empty = serde_json::Value::Null;
        let saved_val = saved.unwrap_or(&empty);
        if let Some(cfg) = self.cfg.as_ref() {
            self.state = RegionState::from_save(cfg, saved_val, seed);
        } else {
            self.state = RegionState::default();
        }
        self.war_log = war_log::WarLog::from_save(saved_val);
        self.last_day = clock_day.max(1);
        self.war_hordes.clear();
        lords_play::reset();
    }

    /// The live region numbers (rotctl `region` reads them).
    pub fn state(&self) -> &RegionState {
        &self.state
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
        for step in 0..days {
            let tick_day = self.last_day + step + 1;
            for ev in self.state.tick_day(cfg) {
                self.war_log.record_event(self.state.day, &ev);
                crate::war_smoke::on_event(self.state.day, &ev);
                self.war_hordes.on_event(tick_day, &ev);
                if let Some(line) = event_line(cfg, &ev) {
                    self.war_log.push(self.state.day, line.clone());
                    on_line(line);
                }
            }
            link::after_tick(&self.state, &mut |line| {
                self.war_log.push(self.state.day, line.clone());
                on_line(line);
            });
        }
        // When capped, the remaining days catch up on later frames.
        self.last_day += days;
        self.war_hordes.prune(self.last_day);
    }

    /// Save value stored under `REGION_SAVE_ID` in `systems.extra`.
    pub fn save_value(&self) -> serde_json::Value {
        let mut val = self.state.to_save();
        self.war_log.write_to_save(&mut val);
        val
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
        RegionEvent::SquadReturned {
            to,
            survivors,
            outcome,
        } => Some(format!(
            "Your squad came back from {}: {survivors} alive ({outcome})",
            place_name(cfg, to)
        )),
        RegionEvent::Raided {
            faction,
            territory,
            food_lost,
        } => Some(format!(
            "{} raided {} ({food_lost:.0} food lost)",
            view::faction_name(faction),
            place_name(cfg, territory)
        )),
        RegionEvent::TributeDemand { faction, food } => Some(format!(
            "{} demand {food:.0} food",
            view::faction_name(faction)
        )),
        RegionEvent::RelationChanged { faction, relation } => Some(format!(
            "{}: relation is now {relation}",
            view::faction_name(faction)
        )),
        RegionEvent::LordRose { name, territory } => Some(format!(
            "A Horde Lord rises: {name} leads the dead at {}",
            place_name(cfg, territory)
        )),
        RegionEvent::LordSlain { name, .. } => {
            Some(format!("{name} is dead. The horde scatters."))
        }
        _ => None,
    }
}

/// Draws the full-screen region map when open; returns `true` if closed this frame.
pub fn draw_hud(
    ctx: &egui::Context,
    region: &mut RegionPlay,
    adapt: &crate::rot_adapt_play::RotAdaptPlay,
    actors: &crate::app::state::ActorsState,
) -> bool {
    view::draw(ctx, region, adapt, actors)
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
