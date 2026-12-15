//! Wires the full-screen `rotland_ui::region_ui` screen to `RegionPlay` and applies orders.

use std::sync::OnceLock;

use engine::egui;
use game::region::RegionOrder;
use rotland_ui::region_ui::{FactionColor, LeaderOption};
use serde::Deserialize;

use super::RegionPlay;
use crate::app::state::ActorsState;

#[derive(Deserialize)]
struct FactionsFile {
    #[serde(default)]
    factions: Vec<FactionEntry>,
}

#[derive(Deserialize)]
struct FactionEntry {
    id: String,
    name: String,
    color: String,
}

static FACTIONS_CACHE: OnceLock<Vec<FactionColor>> = OnceLock::new();

fn faction_colors() -> &'static [FactionColor] {
    FACTIONS_CACHE
        .get_or_init(|| load_factions(&paths::repo_path("data/factions.json")))
        .as_slice()
}

/// Returns the display name for a faction id from `data/factions.json`, falling back to `id`.
pub(crate) fn faction_name(id: &str) -> String {
    faction_colors()
        .iter()
        .find(|f| f.id == id)
        .map(|f| f.name.clone())
        .unwrap_or_else(|| id.to_string())
}

fn load_factions(path: &std::path::Path) -> Vec<FactionColor> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(file) = serde_json::from_str::<FactionsFile>(&text) else {
        return Vec::new();
    };
    file.factions
        .into_iter()
        .filter_map(|f| {
            parse_hex_rgb(&f.color).map(|rgb| FactionColor {
                id: f.id,
                name: f.name,
                rgb,
            })
        })
        .collect()
}

/// Parses `#RRGGBB` or `RRGGBB` into `[r, g, b]`.
pub(crate) fn parse_hex_rgb(hex: &str) -> Option<[u8; 3]> {
    let s = hex.trim().trim_start_matches('#');
    if s.len() != 6 || !s.is_ascii() {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some([r, g, b])
}

/// Returns the territory id targeted by `order` (used to anchor error messages in the side panel).
pub(crate) fn order_territory(order: &RegionOrder) -> &str {
    match order {
        RegionOrder::SetFocus { territory, .. } | RegionOrder::SetLeader { territory, .. } => {
            territory
        }
        RegionOrder::SendCaravan { from, .. } | RegionOrder::SendSquad { from, .. } => from,
        RegionOrder::Diplomacy { faction, .. } => faction,
    }
}

/// Draws the region map screen when open and applies any clicked leader order. Returns `true` if closed this frame.
pub(super) fn draw(
    ctx: &egui::Context,
    region: &mut RegionPlay,
    adapt: &crate::rot_adapt_play::RotAdaptPlay,
    actors: &ActorsState,
) -> bool {
    if !region.view_open {
        return false;
    }
    let Some(cfg) = region.cfg.as_ref() else {
        return false;
    };

    let survivors: Vec<LeaderOption> = crate::camp_jobs_play::view(actors)
        .map(|v| {
            v.workers
                .into_iter()
                .map(|w| LeaderOption {
                    id: w.id,
                    label: if w.role.is_empty() {
                        w.name
                    } else {
                        format!("{} ({})", w.name, w.role)
                    },
                })
                .collect()
        })
        .unwrap_or_default();

    // Same fallback as the UI: current selection, else the player's territory, else the first one.
    let selected = region
        .ui
        .selected
        .clone()
        .or_else(|| {
            region
                .state
                .territory_at(cfg, actors.player.x, actors.player.z)
                .map(|t| t.id.clone())
        })
        .or_else(|| cfg.territories.first().map(|t| t.id.clone()));
    let weights = selected.map(|id| adapt.weights_for(&id));

    let out = rotland_ui::region_ui::draw(
        ctx,
        cfg,
        &region.state,
        &mut region.ui,
        [actors.player.x, actors.player.z],
        &survivors,
        faction_colors(),
        weights.as_deref(),
    );

    if let Some(order) = out.order {
        let tid = order_territory(&order).to_string();
        match region.state.apply_order(cfg, &order) {
            Ok(()) => region.ui.clear_error(),
            Err(err) => region.ui.set_error(&tid, err),
        }
    }

    if out.close {
        region.view_open = false;
        region.ui.clear_error();
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hex_rgb_handles_valid_and_invalid_strings() {
        assert_eq!(parse_hex_rgb("#d9a441"), Some([0xd9, 0xa4, 0x41]));
        assert_eq!(parse_hex_rgb("5aa9d6"), Some([0x5a, 0xa9, 0xd6]));
        assert_eq!(parse_hex_rgb("#xyz123"), None);
        assert_eq!(parse_hex_rgb("#1234"), None);
    }

    #[test]
    fn order_territory_extracts_source_holding() {
        let f = RegionOrder::SetFocus {
            territory: "camp".into(),
            focus: "food".into(),
        };
        let l = RegionOrder::SetLeader {
            territory: "halden".into(),
            survivor: Some("s1".into()),
        };
        let c = RegionOrder::SendCaravan {
            from: "camp".into(),
            to: "halden".into(),
            food: 25.0,
        };
        let s = RegionOrder::SendSquad {
            from: "camp".into(),
            to: "halden".into(),
            size: 5,
            mission: "attack".into(),
        };
        let d = RegionOrder::Diplomacy {
            faction: "scrap_raiders".into(),
            action: "truce".into(),
        };
        assert_eq!(order_territory(&f), "camp");
        assert_eq!(order_territory(&l), "halden");
        assert_eq!(order_territory(&c), "camp");
        assert_eq!(order_territory(&s), "camp");
        assert_eq!(order_territory(&d), "scrap_raiders");
    }
}
