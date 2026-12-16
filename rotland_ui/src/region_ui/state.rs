//! UI state, output events, palette colors, and coordinate math for the region map screen.

use engine::egui::{pos2, Color32, Pos2, Rect};
use game::region::{RegionConfig, RegionOrder, TerritoryDef};

/// Display metadata and swatch color for one faction from `data/factions.json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactionColor {
    pub id: String,
    pub name: String,
    pub rgb: [u8; 3],
}

/// One camp survivor that can be assigned as a holding leader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaderOption {
    pub id: String,
    pub label: String,
}

/// One region event entry shown in the War log tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WarLogEntry {
    pub day: i32,
    pub text: String,
}

/// Active right-hand panel tab on the region map screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RegionTab {
    #[default]
    Territory,
    Factions,
    WarLog,
}

/// Output returned each frame by `region_ui::draw` for the game layer to apply.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionUiOut {
    pub close: bool,
    pub order: Option<RegionOrder>,
}

/// Persistent UI state for the full-screen region map while open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegionUiState {
    pub selected: Option<String>,
    pub caravan_target: Option<String>,
    pub squad_target: Option<String>,
    pub squad_size: Option<u32>,
    pub tab: RegionTab,
    /// Last failed order `(territory_or_faction_id, error_message)` shown in red under the order buttons.
    pub order_error: Option<(String, String)>,
    /// Each territory's last drawn centre `(id, [x, y])` in 1920x1080 screen pixels (rotctl `region` / `click`).
    pub centres: Vec<(String, [i32; 2])>,
}

impl RegionUiState {
    /// Records an order failure message for `territory`.
    pub fn set_error(&mut self, territory: &str, message: String) {
        self.order_error = Some((territory.to_string(), message));
    }

    /// Clears any visible order failure message.
    pub fn clear_error(&mut self) {
        self.order_error = None;
    }
}

pub(super) const BG_BACKDROP: Color32 = Color32::from_rgb(24, 21, 17);
pub(super) const BG_PARCHMENT: Color32 = Color32::from_rgb(36, 32, 26);
pub(super) const BG_PANEL: Color32 = Color32::from_rgb(30, 27, 22);
pub(super) const BORDER_BRASS: Color32 = Color32::from_rgb(104, 90, 68);
pub(super) const TEXT_CREAM: Color32 = Color32::from_rgb(238, 228, 204);
pub(super) const TEXT_MUTED: Color32 = Color32::from_rgb(174, 163, 142);
pub(super) const COL_PLAYER: Color32 = Color32::from_rgb(76, 166, 92);
pub(super) const COL_ZOMBIES: Color32 = Color32::from_rgb(138, 34, 34);
pub(super) const COL_NONE: Color32 = Color32::from_rgb(116, 116, 116);
pub(super) const COL_THREAT: Color32 = Color32::from_rgb(228, 48, 42);
pub(super) const COL_SELECTED: Color32 = Color32::from_rgb(245, 224, 150);

/// Circle fill color for a territory owner id.
pub fn owner_color(owner: &str, factions: &[FactionColor]) -> Color32 {
    match owner {
        "player" => COL_PLAYER,
        "zombies" => COL_ZOMBIES,
        "none" => COL_NONE,
        other => factions
            .iter()
            .find(|f| f.id == other)
            .map(|f| Color32::from_rgb(f.rgb[0], f.rgb[1], f.rgb[2]))
            .unwrap_or(COL_NONE),
    }
}

/// Human-readable display label for a territory owner id.
pub fn owner_label(owner: &str, factions: &[FactionColor]) -> String {
    match owner {
        "player" => "Player (You)".to_string(),
        "zombies" => "Zombies".to_string(),
        "none" => "Unclaimed".to_string(),
        other => factions
            .iter()
            .find(|f| f.id == other)
            .map(|f| f.name.clone())
            .unwrap_or_else(|| other.to_string()),
    }
}

/// World-space bounding box `(min_xz, max_xz)` covering all territory centers.
pub fn map_bounds(cfg: &RegionConfig) -> ([f32; 2], [f32; 2]) {
    if cfg.territories.is_empty() {
        return ([-1000.0, -1000.0], [1000.0, 1000.0]);
    }
    let mut min_x = f32::INFINITY;
    let mut min_z = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_z = f32::NEG_INFINITY;
    for t in &cfg.territories {
        min_x = min_x.min(t.center[0]);
        min_z = min_z.min(t.center[1]);
        max_x = max_x.max(t.center[0]);
        max_z = max_z.max(t.center[1]);
    }
    ([min_x, min_z], [max_x, max_z])
}

/// Uniform pixels-per-metre scale that fits `bounds` inside `rect` with `pad` pixels on each edge.
pub fn fit_scale(bounds: ([f32; 2], [f32; 2]), rect: Rect, pad: f32) -> f32 {
    let usable_w = (rect.width() - pad * 2.0).max(40.0);
    let usable_h = (rect.height() - pad * 2.0).max(40.0);
    let span_x = (bounds.1[0] - bounds.0[0]).max(1.0);
    let span_z = (bounds.1[1] - bounds.0[1]).max(1.0);
    (usable_w / span_x).min(usable_h / span_z)
}

/// Maps world `[x, z]` onto screen pixels inside `rect`, centered with uniform scale.
pub fn world_to_canvas(world: [f32; 2], bounds: ([f32; 2], [f32; 2]), rect: Rect, pad: f32) -> Pos2 {
    let scale = fit_scale(bounds, rect, pad);
    let mid_x = (bounds.0[0] + bounds.1[0]) * 0.5;
    let mid_z = (bounds.0[1] + bounds.1[1]) * 0.5;
    let center = rect.center();
    pos2(
        center.x + (world[0] - mid_x) * scale,
        center.y + (world[1] - mid_z) * scale,
    )
}

/// Screen pixel radius for one territory circle.
pub fn territory_screen_radius(def: &TerritoryDef, px_per_metre: f32) -> f32 {
    (def.radius * px_per_metre).clamp(11.0, 44.0)
}

/// Finds the clicked territory; prefers smaller overlapping circles (e.g. mall inside city).
pub fn hit_test_territory(
    territories: &[TerritoryDef],
    pointer: Pos2,
    bounds: ([f32; 2], [f32; 2]),
    rect: Rect,
    pad: f32,
) -> Option<&str> {
    let scale = fit_scale(bounds, rect, pad);
    let mut best: Option<(&str, f32, f32)> = None;
    for def in territories {
        let pos = world_to_canvas(def.center, bounds, rect, pad);
        let radius = territory_screen_radius(def, scale);
        let dist = pos.distance(pointer);
        if dist <= radius + 6.0 {
            let better = best.is_none_or(|(_, prev_r, prev_d)| {
                radius < prev_r - 0.5 || ((radius - prev_r).abs() <= 0.5 && dist < prev_d)
            });
            if better {
                best = Some((def.id.as_str(), radius, dist));
            }
        }
    }
    best.map(|(id, _, _)| id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_cfg() -> RegionConfig {
        RegionConfig::from_json(
            r#"{"territories":[
                {"id":"city","name":"City","center":[0,0],"radius":600,"kind":"city","startOwner":"zombies","population":0},
                {"id":"mall","name":"Mall","center":[150,150],"radius":160,"kind":"mall","startOwner":"zombies","population":0},
                {"id":"town","name":"Town","center":[-1000,-1000],"radius":150,"kind":"town","startOwner":"free_traders","population":30}
            ]}"#,
        )
        .unwrap()
    }

    #[test]
    fn owner_colors_and_labels_cover_specials_and_factions() {
        let factions = vec![FactionColor {
            id: "free_traders".into(),
            name: "Free Traders".into(),
            rgb: [90, 169, 214],
        }];
        assert_eq!(owner_color("player", &factions), COL_PLAYER);
        assert_eq!(owner_color("zombies", &factions), COL_ZOMBIES);
        assert_eq!(owner_color("none", &factions), COL_NONE);
        assert_eq!(owner_color("free_traders", &factions), Color32::from_rgb(90, 169, 214));
        assert_eq!(owner_label("free_traders", &factions), "Free Traders");
        assert_eq!(owner_label("player", &factions), "Player (You)");
    }

    #[test]
    fn hit_test_prefers_smaller_nested_territory() {
        let cfg = sample_cfg();
        let bounds = map_bounds(&cfg);
        let rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(800.0, 600.0));
        let mall_pos = world_to_canvas([150.0, 150.0], bounds, rect, 48.0);
        assert_eq!(
            hit_test_territory(&cfg.territories, mall_pos, bounds, rect, 48.0),
            Some("mall")
        );
        let city_edge = world_to_canvas([0.0, 0.0], bounds, rect, 48.0);
        assert_eq!(
            hit_test_territory(&cfg.territories, city_edge, bounds, rect, 48.0),
            Some("city")
        );
    }
}
