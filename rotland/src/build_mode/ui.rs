//! egui UI rendering for the build mode part picker, costs, status messages, and ghost tint overlay.

use engine::egui::{self, Align2, Color32, FontId, Pos2, Rect, RichText, Stroke, vec2};
use engine::render::Camera;
use game::Inventory;
use glam::Vec4;

use super::state::BuildModeState;
use super::types::part_display_name;

/// Draws the build mode egui UI: part picker, costs, status panel, and projected ghost tint overlay.
pub fn draw_build_mode_ui(
    ctx: &egui::Context,
    state: &BuildModeState,
    inventory: Option<&Inventory>,
    camera: &Camera,
) {
    if !state.active {
        return;
    }

    let screen_rect = ctx.content_rect();
    let aspect = screen_rect.width() / screen_rect.height().max(1.0);
    let view_proj = camera.view_proj(aspect);

    draw_ghost_overlay(ctx, state, view_proj, screen_rect);
    draw_bottom_panel(ctx, state, inventory);
}

/// 1. Projected 2D tint overlay for the ghost preview in the 3D world.
fn draw_ghost_overlay(
    ctx: &egui::Context,
    state: &BuildModeState,
    view_proj: glam::Mat4,
    screen_rect: Rect,
) {
    if let Some(placement) = &state.current_placement {
        let is_ok = state.last_error.is_none();
        let (fill, stroke_col) = ghost_colors(is_ok);
        let Some(rect) = ghost_screen_rect(placement, view_proj, screen_rect) else {
            return;
        };
        paint_ghost_overlay(ctx, rect, screen_rect, fill, stroke_col, is_ok);
    }
}

/// The fill and stroke colours of the ghost tint (green when placeable, red when blocked).
fn ghost_colors(is_ok: bool) -> (Color32, Color32) {
    if is_ok {
        (
            Color32::from_rgba_unmultiplied(40, 220, 80, 85), // new: DECISIONS 2026-11-22
            Color32::from_rgb(60, 255, 110), // new: DECISIONS 2026-11-22
        )
    } else {
        (
            Color32::from_rgba_unmultiplied(230, 40, 40, 95), // new: DECISIONS 2026-11-22
            Color32::from_rgb(255, 60, 60), // new: DECISIONS 2026-11-22
        )
    }
}

/// The projected screen rectangle of the ghost box, when any corner is visible.
fn ghost_screen_rect(
    placement: &game::building::Placement,
    view_proj: glam::Mat4,
    screen_rect: Rect,
) -> Option<Rect> {
    let is_edge = game::building::is_edge_part(&placement.part);
    let (hx, hy, hz) = if is_edge {
        (1.0, 1.5, 0.15) // new: DECISIONS 2026-11-22
    } else {
        (1.0, 0.1, 1.0) // new: DECISIONS 2026-11-22
    };

    let (sy, cy) = placement.yaw.sin_cos();
    let rotate = |lx: f32, lz: f32| -> (f32, f32) {
        (lx * cy - lz * sy, lx * sy + lz * cy)
    };

    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    let mut any_visible = false;

    for dx in [-hx, hx] {
        for dz in [-hz, hz] {
            let (rx, rz) = rotate(dx, dz);
            for dy in [0.0, hy * 2.0] {
                let wx = placement.position.x + rx;
                let wy = placement.position.y + dy;
                let wz = placement.position.z + rz;
                let clip = view_proj * Vec4::new(wx, wy, wz, 1.0);
                if clip.w > 0.05 { // new: DECISIONS 2026-11-22
                    let ndc_x = clip.x / clip.w;
                    let ndc_y = clip.y / clip.w;
                    if (-1.5..=1.5).contains(&ndc_x) && (-1.5..=1.5).contains(&ndc_y) { // new: DECISIONS 2026-11-22
                        let sx = (ndc_x * 0.5 + 0.5) * screen_rect.width() + screen_rect.min.x; // new: DECISIONS 2026-11-22
                        let sy = (-ndc_y * 0.5 + 0.5) * screen_rect.height() + screen_rect.min.y; // new: DECISIONS 2026-11-22
                        min_x = min_x.min(sx);
                        max_x = max_x.max(sx);
                        min_y = min_y.min(sy);
                        max_y = max_y.max(sy);
                        any_visible = true;
                    }
                }
            }
        }
    }

    if any_visible && max_x > min_x && max_y > min_y {
        let padding = 4.0; // new: DECISIONS 2026-11-22
        Some(Rect::from_min_max(
            Pos2::new(min_x - padding, min_y - padding),
            Pos2::new(max_x + padding, max_y + padding),
        ))
    } else {
        None
    }
}

/// Paints the ghost tint rectangle, its outline and the READY/BLOCKED badge.
fn paint_ghost_overlay(
    ctx: &egui::Context,
    rect: Rect,
    screen_rect: Rect,
    fill: Color32,
    stroke_col: Color32,
    is_ok: bool,
) {
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::unique("build_mode_ghost_overlay"),
    ));

    painter.rect_filled(rect, 4.0, fill); // new: DECISIONS 2026-11-22
    painter.rect_stroke(rect, 4.0, Stroke::new(2.5, stroke_col), egui::StrokeKind::Middle); // new: DECISIONS 2026-11-22

    let badge_text = if is_ok {
        "READY TO PLACE"
    } else {
        "BLOCKED"
    };
    let badge_pos = Pos2::new(rect.center().x, (rect.min.y - 12.0).max(screen_rect.min.y + 10.0)); // new: DECISIONS 2026-11-22
    painter.text(
        badge_pos,
        Align2::CENTER_CENTER,
        badge_text,
        FontId::proportional(12.0), // new: DECISIONS 2026-11-22
        stroke_col,
    );
}

/// 2. Part picker and status panel (bottom-center of screen).
fn draw_bottom_panel(ctx: &egui::Context, state: &BuildModeState, inventory: Option<&Inventory>) {
    let selected_id = state.selected_part();
    let part_name = part_display_name(selected_id);
    let def = state.config.get(selected_id);

    egui::Area::new(egui::Id::unique("build_mode_bottom_panel"))
        .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -90.0)) // new: DECISIONS 2026-11-22
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let frame = egui::Frame::window(ui.style())
                .fill(Color32::from_rgba_unmultiplied(20, 22, 28, 230)) // new: DECISIONS 2026-11-22
                .stroke(Stroke::new(1.0, Color32::from_rgb(90, 95, 110))) // new: DECISIONS 2026-11-22
                .inner_margin(egui::Margin::symmetric(14, 8)); // new: DECISIONS 2026-11-22

            frame.show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("BUILD MODE")
                            .font(FontId::proportional(12.0)) // new: DECISIONS 2026-11-22
                            .color(Color32::from_rgb(255, 200, 70))
                            .strong(),
                    );

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("<  {part_name}  >"))
                                .font(FontId::proportional(17.0)) // new: DECISIONS 2026-11-22
                                .color(Color32::WHITE)
                                .strong(),
                        );
                        ui.label(
                            RichText::new(format!("(Rot: {}°)", state.rotation as u32 * 90)) // new: DECISIONS 2026-11-22
                                .font(FontId::proportional(13.0)) // new: DECISIONS 2026-11-22
                                .color(Color32::from_rgb(180, 185, 200)),
                        );
                    });

                    // Cost line
                    draw_cost_line(ui, def.map(|d| &d.cost), inventory);

                    draw_status_messages(ui, state);
                });
            });
        });
}

/// The cost line: each part's price and how many the player has.
fn draw_cost_line(
    ui: &mut egui::Ui,
    cost: Option<&std::collections::HashMap<String, u32>>,
    inventory: Option<&Inventory>,
) {
    let Some(cost) = cost else {
        return;
    };
    let mut cost_parts = Vec::new();
    for (item, qty) in cost {
        let available = inventory.map(|inv| inv.count(item)).unwrap_or(0);
        let color = if available >= *qty {
            Color32::from_rgb(120, 220, 120)
        } else {
            Color32::from_rgb(255, 100, 100)
        };
        cost_parts.push((format!("{item}: {qty} (have {available})"), color));
    }

    if !cost_parts.is_empty() {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Cost: ").color(Color32::from_rgb(170, 175, 190)));
            for (text, col) in cost_parts {
                ui.label(RichText::new(text).color(col).strong());
            }
        });
    }
}

/// The placement status, the aimed part's tier, the toast message, and the controls cheat sheet.
fn draw_status_messages(ui: &mut egui::Ui, state: &BuildModeState) {
    // Placement status message
    if let Some(err) = state.last_error {
        ui.label(
            RichText::new(format!("Cannot place: {err}"))
                .font(FontId::proportional(13.0)) // new: DECISIONS 2026-11-22
                .color(Color32::from_rgb(255, 90, 90))
                .strong(),
        );
    } else if state.current_placement.is_some() {
        ui.label(
            RichText::new("Ready to place (Left Click)")
                .font(FontId::proportional(13.0)) // new: DECISIONS 2026-11-22
                .color(Color32::from_rgb(80, 240, 120))
                .strong(),
        );
    }

    draw_aimed_part(ui, state);

    // Toast message if active
    if let Some(ref toast) = state.toast {
        ui.label(
            RichText::new(toast)
                .font(FontId::proportional(12.0)) // new: DECISIONS 2026-11-22
                .color(Color32::from_rgb(240, 220, 130)),
        );
    }

    // Controls cheat sheet
    ui.label(
        RichText::new("[Wheel / 1-9] Cycle  [R] Rotate  [LMB] Place  [RMB] Remove (refund)  [U] Upgrade  [E] Door  [Esc/B] Exit")
            .font(FontId::proportional(11.0)) // new: DECISIONS 2026-11-22
            .color(Color32::from_rgb(150, 155, 170)),
    );
}

/// The aimed placed part: its tier and health, then the next tier and what it costs.
fn draw_aimed_part(ui: &mut egui::Ui, state: &BuildModeState) {
    let Some(part) = state.aimed_part_id.and_then(|id| state.base.get(id)) else {
        return;
    };
    let tiers = &state.config.tiers;
    ui.label(
        RichText::new(format!(
            "Aimed: {} [{}]  {:.0}/{:.0} HP",
            part_display_name(&part.part),
            tiers.name(part.tier_id()),
            part.hp,
            part.max_hp(&state.config)
        ))
        .font(FontId::proportional(12.0))
        .color(Color32::from_rgb(200, 205, 220)),
    );
    match tiers.next(part.tier_id()) {
        Some(next) => {
            let cost = tiers
                .tier(next)
                .map(|t| cost_text(&t.upgrade_cost))
                .unwrap_or_default();
            ui.label(
                RichText::new(format!("[U] Upgrade to {}: {cost}", tiers.name(next)))
                    .font(FontId::proportional(12.0))
                    .color(Color32::from_rgb(255, 200, 70)),
            );
        }
        None => {
            ui.label(
                RichText::new("Best tier")
                    .font(FontId::proportional(12.0))
                    .color(Color32::from_rgb(150, 155, 170)),
            );
        }
    }
}

/// "wood 4, scrap_metal 2" for an upgrade price; "free" when it costs nothing.
fn cost_text(cost: &std::collections::HashMap<String, u32>) -> String {
    if cost.is_empty() {
        return "free".to_string();
    }
    let mut parts: Vec<String> = cost.iter().map(|(item, qty)| format!("{item} {qty}")).collect();
    parts.sort();
    parts.join(", ")
}
