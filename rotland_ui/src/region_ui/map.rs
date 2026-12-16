//! Interactive map canvas for the full-screen region screen.

use engine::egui::{
    self, pos2, vec2, Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind,
};
use game::region::lords::HordeLord;
use game::region::{RegionConfig, RegionState, Territory, TerritoryDef};

use super::state::{
    fit_scale, hit_test_territory, map_bounds, owner_color, territory_screen_radius,
    world_to_canvas, FactionColor, RegionTab, RegionUiState, BG_PARCHMENT, BORDER_BRASS,
    COL_NONE, COL_PLAYER, COL_SELECTED, COL_THREAT, COL_ZOMBIES, TEXT_CREAM, TEXT_MUTED,
};

const CANVAS_PAD: f32 = 56.0; // new: DECISIONS 2026-12-15 (margin around outermost territories + labels)

/// Draws the parchment map canvas, handles territory clicks, and paints the legend strip.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_map_canvas(
    ui: &mut egui::Ui,
    cfg: &RegionConfig,
    state: &RegionState,
    ui_state: &mut RegionUiState,
    player_xz: [f32; 2],
    factions: &[FactionColor],
    burning: &[&str],
) {
    let legend_h = 34.0;
    let avail = ui.available_size() - vec2(0.0, legend_h);
    let (rect, response) = ui.allocate_exact_size(
        vec2(avail.x.max(240.0), avail.y.max(240.0)),
        Sense::click(),
    );

    let bounds = map_bounds(cfg);
    let scale = fit_scale(bounds, rect, CANVAS_PAD);
    store_centres(ui, cfg, ui_state, bounds, rect);

    if response.clicked()
        && let Some(ptr) = response.interact_pointer_pos()
        && let Some(hit) = hit_test_territory(&cfg.territories, ptr, bounds, rect, CANVAS_PAD)
    {
        if ui_state.selected.as_deref() != Some(hit) || ui_state.tab != RegionTab::Territory {
            ui_state.clear_error();
        }
        ui_state.selected = Some(hit.to_string());
        ui_state.tab = RegionTab::Territory;
    }

    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4.0, BG_PARCHMENT);
    painter.rect_stroke(rect, 4.0, Stroke::new(1.5, BORDER_BRASS), StrokeKind::Inside);

    draw_neighbour_lines(&painter, cfg, bounds, rect);
    draw_territories(&painter, cfg, state, ui_state, bounds, rect, scale, factions, burning);
    draw_squads(&painter, cfg, state, bounds, rect, scale);
    draw_player_dot(&painter, player_xz, bounds, rect);

    ui.add_space(6.0);
    draw_legend(ui, factions);
}

/// Stores each territory centre in 1920x1080 screen pixels, so rotctl `click` can hit it.
fn store_centres(
    ui: &egui::Ui,
    cfg: &RegionConfig,
    ui_state: &mut RegionUiState,
    bounds: ([f32; 2], [f32; 2]),
    rect: Rect,
) {
    let screen = ui.ctx().content_rect();
    let to_px = |p: Pos2| {
        [
            (p.x / screen.width().max(1.0) * 1920.0).round() as i32,
            (p.y / screen.height().max(1.0) * 1080.0).round() as i32,
        ]
    };
    ui_state.centres = cfg
        .territories
        .iter()
        .map(|t| (t.id.clone(), to_px(world_to_canvas(t.center, bounds, rect, CANVAS_PAD))))
        .collect();
}

fn draw_neighbour_lines(
    painter: &egui::Painter,
    cfg: &RegionConfig,
    bounds: ([f32; 2], [f32; 2]),
    rect: Rect,
) {
    let line_col = Color32::from_rgba_unmultiplied(168, 152, 124, 115);
    let stroke = Stroke::new(1.5, line_col);
    for pair in &cfg.neighbours {
        if let (Some(a), Some(b)) = (cfg.territory(&pair[0]), cfg.territory(&pair[1])) {
            let pa = world_to_canvas(a.center, bounds, rect, CANVAS_PAD);
            let pb = world_to_canvas(b.center, bounds, rect, CANVAS_PAD);
            painter.line_segment([pa, pb], stroke);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_territories(
    painter: &egui::Painter,
    cfg: &RegionConfig,
    state: &RegionState,
    ui_state: &RegionUiState,
    bounds: ([f32; 2], [f32; 2]),
    rect: Rect,
    scale: f32,
    factions: &[FactionColor],
    burning: &[&str],
) {
    // Paint larger regions first so nested sites (mall, sewers) draw cleanly on top.
    let mut order: Vec<&TerritoryDef> = cfg.territories.iter().collect();
    order.sort_by(|a, b| b.radius.total_cmp(&a.radius));

    for def in order {
        let live = state.get(&def.id);
        let lord = state.lords.iter().find(|l| l.territory == def.id);
        let is_burning = burning.contains(&def.id.as_str());
        let pos = world_to_canvas(def.center, bounds, rect, CANVAS_PAD);
        let r = territory_screen_radius(def, scale);
        let selected = ui_state.selected.as_deref() == Some(def.id.as_str());
        paint_one_territory(painter, def, live, lord, is_burning, pos, r, selected, factions);
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_one_territory(
    painter: &egui::Painter,
    def: &TerritoryDef,
    live: Option<&Territory>,
    lord: Option<&HordeLord>,
    is_burning: bool,
    pos: Pos2,
    r: f32,
    selected: bool,
    factions: &[FactionColor],
) {
    let owner = live.map_or(def.start_owner.as_str(), |t| t.owner.as_str());
    let fill = owner_color(owner, factions);
    let threat = live.map_or(0.0, |t| t.threat.clamp(0.0, 1.0));
    let horde = live.map_or(0.0, |t| t.horde.max(0.0));

    if threat > 0.01 {
        let alpha = (115.0 + 140.0 * threat).round() as u8;
        let ring_col = Color32::from_rgba_unmultiplied(
            COL_THREAT.r(),
            COL_THREAT.g(),
            COL_THREAT.b(),
            alpha,
        );
        painter.circle_stroke(pos, r + 4.5, Stroke::new(1.5 + 2.5 * threat, ring_col));
    }

    let border = if selected {
        Stroke::new(2.5, COL_SELECTED)
    } else {
        Stroke::new(1.5, Color32::from_rgb(20, 18, 15))
    };
    painter.circle(pos, r, fill, border);

    if horde >= 0.5 {
        let badge_pos = pos + vec2(r * 0.68, -r * 0.68);
        draw_skull_count(painter, badge_pos, horde);
    }

    if is_burning {
        let flame_pos = pos + vec2(-r * 0.72, -r * 0.68);
        draw_flame_mark(painter, flame_pos);
    }

    if let Some(lord) = lord {
        draw_lord_crown_and_name(painter, pos + vec2(0.0, -r - 11.0), &lord.name);
    }

    let label_pos = pos + vec2(0.0, r + 5.0);
    let text_col = if selected { COL_SELECTED } else { TEXT_CREAM };
    painter.text(
        label_pos + vec2(1.0, 1.0),
        Align2::CENTER_TOP,
        def.name.as_str(),
        FontId::proportional(12.0),
        Color32::from_black_alpha(220),
    );
    painter.text(
        label_pos,
        Align2::CENTER_TOP,
        def.name.as_str(),
        FontId::proportional(12.0),
        text_col,
    );
}

fn draw_skull_count(painter: &egui::Painter, at: Pos2, horde: f32) {
    let bone = Color32::from_rgb(236, 230, 218);
    let dark = Color32::from_rgb(24, 18, 18);
    painter.circle(at, 5.5, bone, Stroke::new(1.0, dark));
    painter.circle_filled(at + vec2(-1.8, -0.7), 1.2, dark);
    painter.circle_filled(at + vec2(1.8, -0.7), 1.2, dark);
    painter.line_segment([at + vec2(-1.8, 2.5), at + vec2(1.8, 2.5)], Stroke::new(1.0, dark));

    let count = format!("{horde:.0}");
    let text_pos = at + vec2(7.5, 0.0);
    painter.text(
        text_pos + vec2(1.0, 1.0),
        Align2::LEFT_CENTER,
        count.as_str(),
        FontId::proportional(11.5),
        Color32::from_black_alpha(230),
    );
    painter.text(
        text_pos,
        Align2::LEFT_CENTER,
        count.as_str(),
        FontId::proportional(11.5),
        Color32::from_rgb(255, 196, 188),
    );
}

fn draw_flame_mark(painter: &egui::Painter, at: Pos2) {
    let dark = Color32::from_rgb(24, 18, 15);
    let outer = vec![
        at + vec2(0.0, -7.5),
        at + vec2(4.5, 1.0),
        at + vec2(0.0, 5.5),
        at + vec2(-4.5, 1.0),
    ];
    painter.add(egui::Shape::convex_polygon(
        outer,
        Color32::from_rgb(245, 96, 36),
        Stroke::new(1.0, dark),
    ));
    let inner = vec![
        at + vec2(0.0, -3.5),
        at + vec2(2.2, 1.5),
        at + vec2(0.0, 4.0),
        at + vec2(-2.2, 1.5),
    ];
    painter.add(egui::Shape::convex_polygon(
        inner,
        Color32::from_rgb(255, 214, 72),
        Stroke::NONE,
    ));
}

fn draw_lord_crown_and_name(painter: &egui::Painter, at: Pos2, name: &str) {
    let gold = Color32::from_rgb(245, 200, 72);
    let dark = Color32::from_rgb(24, 18, 12);
    let gem = Color32::from_rgb(218, 56, 52);

    let left_prong = vec![
        at + vec2(-5.5, 2.0),
        at + vec2(-5.5, -3.5),
        at + vec2(-2.0, 2.0),
    ];
    let center_prong = vec![
        at + vec2(-2.6, 2.0),
        at + vec2(0.0, -4.5),
        at + vec2(2.6, 2.0),
    ];
    let right_prong = vec![
        at + vec2(2.0, 2.0),
        at + vec2(5.5, -3.5),
        at + vec2(5.5, 2.0),
    ];
    painter.add(egui::Shape::convex_polygon(left_prong, gold, Stroke::NONE));
    painter.add(egui::Shape::convex_polygon(center_prong, gold, Stroke::NONE));
    painter.add(egui::Shape::convex_polygon(right_prong, gold, Stroke::NONE));

    let base = Rect::from_min_max(at + vec2(-5.5, 1.5), at + vec2(5.5, 4.0));
    painter.rect_filled(base, 0.5, gold);

    let outline = Stroke::new(1.0, dark);
    let pts = [
        at + vec2(-5.5, 4.0),
        at + vec2(-5.5, -3.5),
        at + vec2(-2.2, 0.8),
        at + vec2(0.0, -4.5),
        at + vec2(2.2, 0.8),
        at + vec2(5.5, -3.5),
        at + vec2(5.5, 4.0),
        at + vec2(-5.5, 4.0),
    ];
    for pair in pts.windows(2) {
        painter.line_segment([pair[0], pair[1]], outline);
    }
    painter.circle_filled(at + vec2(-5.5, -3.5), 1.1, gem);
    painter.circle_filled(at + vec2(0.0, -4.5), 1.1, gem);
    painter.circle_filled(at + vec2(5.5, -3.5), 1.1, gem);

    let name_pos = at + vec2(0.0, -6.5);
    let name_col = Color32::from_rgb(248, 214, 112);
    painter.text(
        name_pos + vec2(1.0, 1.0),
        Align2::CENTER_BOTTOM,
        name,
        FontId::proportional(11.5),
        Color32::from_black_alpha(230),
    );
    painter.text(
        name_pos,
        Align2::CENTER_BOTTOM,
        name,
        FontId::proportional(11.5),
        name_col,
    );
}

fn draw_squads(
    painter: &egui::Painter,
    cfg: &RegionConfig,
    state: &RegionState,
    bounds: ([f32; 2], [f32; 2]),
    rect: Rect,
    scale: f32,
) {
    for sq in &state.squads {
        let (Some(from_def), Some(to_def)) = (cfg.territory(&sq.from), cfg.territory(&sq.to)) else {
            continue;
        };
        let p_from = world_to_canvas(from_def.center, bounds, rect, CANVAS_PAD);
        let p_to = world_to_canvas(to_def.center, bounds, rect, CANVAS_PAD);
        let delta = p_to - p_from;
        let len = delta.length();
        if len < 4.0 {
            continue;
        }
        let dir = delta / len;
        let perp = vec2(-dir.y, dir.x);
        let r_from = territory_screen_radius(from_def, scale);
        let r_to = territory_screen_radius(to_def, scale);
        let offset = perp * 5.0;
        let (start, end) = if len > r_from + r_to + 14.0 {
            (
                p_from + dir * (r_from + 2.0) + offset,
                p_to - dir * (r_to + 3.0) + offset,
            )
        } else {
            (
                p_from + dir * (len * 0.2) + offset,
                p_to - dir * (len * 0.2) + offset,
            )
        };

        let col = squad_color(&sq.mission);
        let stroke = Stroke::new(2.2, col);
        painter.line_segment([start, end], stroke);

        let head_len = 7.5_f32.min((end - start).length() * 0.5);
        let head_w = 4.5;
        let base = end - dir * head_len;
        painter.line_segment([end, base + perp * head_w], stroke);
        painter.line_segment([end, base - perp * head_w], stroke);

        let mid = pos2((start.x + end.x) * 0.5, (start.y + end.y) * 0.5) + perp * 9.0;
        let label = sq.size.to_string();
        painter.text(
            mid + vec2(1.0, 1.0),
            Align2::CENTER_CENTER,
            label.as_str(),
            FontId::proportional(11.0),
            Color32::from_black_alpha(230),
        );
        painter.text(
            mid,
            Align2::CENTER_CENTER,
            label.as_str(),
            FontId::proportional(11.0),
            col,
        );
    }
}

fn squad_color(mission: &str) -> Color32 {
    match mission {
        "attack" => Color32::from_rgb(238, 128, 74),
        "defend" => Color32::from_rgb(108, 204, 132),
        "scout" => Color32::from_rgb(122, 198, 232),
        _ => COL_SELECTED,
    }
}

fn draw_player_dot(
    painter: &egui::Painter,
    player_xz: [f32; 2],
    bounds: ([f32; 2], [f32; 2]),
    rect: Rect,
) {
    let raw = world_to_canvas(player_xz, bounds, rect, CANVAS_PAD);
    let clamped = pos2(
        raw.x.clamp(rect.min.x + 12.0, rect.max.x - 12.0),
        raw.y.clamp(rect.min.y + 16.0, rect.max.y - 12.0),
    );
    let dot_col = Color32::from_rgb(245, 210, 75);
    painter.circle(
        clamped,
        5.5,
        dot_col,
        Stroke::new(1.5, Color32::from_rgb(20, 18, 15)),
    );
    let label_pos = clamped + vec2(0.0, -8.0);
    painter.text(
        label_pos + vec2(1.0, 1.0),
        Align2::CENTER_BOTTOM,
        "You",
        FontId::proportional(11.5),
        Color32::from_black_alpha(230),
    );
    painter.text(
        label_pos,
        Align2::CENTER_BOTTOM,
        "You",
        FontId::proportional(11.5),
        dot_col,
    );
}

fn draw_legend(ui: &mut egui::Ui, factions: &[FactionColor]) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(10.0, 4.0);
        legend_swatch(ui, COL_PLAYER, "Player");
        legend_swatch(ui, COL_ZOMBIES, "Zombies");
        legend_swatch(ui, COL_NONE, "None");
        for f in factions {
            legend_swatch(ui, Color32::from_rgb(f.rgb[0], f.rgb[1], f.rgb[2]), &f.name);
        }
        ui.label(
            RichText::new("| Red ring: threat | Skull: horde | Crown: lord | Flame: burning | Gold dot: you | Arrow: squad")
                .size(11.5)
                .color(TEXT_MUTED),
        );
    });
}

fn legend_swatch(ui: &mut egui::Ui, color: Color32, label: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
        let (swatch, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
        ui.painter().circle(
            swatch.center(),
            4.5,
            color,
            Stroke::new(1.0, Color32::from_rgb(20, 18, 15)),
        );
        ui.label(RichText::new(label).size(11.5).color(TEXT_CREAM));
    });
}
