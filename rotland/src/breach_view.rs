//! R84 F1 view "object health" (off by default): a short list of the doors, windows and
//! barricades near the player with health, boards and damage state.

use engine::egui;
use game::building::breach::{damage_state, max_hp, BreachConfig};
use game::building::{BaseState, BuildConfig};
use glam::Vec3;

/// Only parts this close (metres, horizontal) are listed.
const LIST_RANGE_M: f32 = 15.0; // new: DECISIONS 2026-12-06 (a few parts around the player)
/// Longest list shown on screen.
const LIST_MAX: usize = 8; // new: DECISIONS 2026-12-06 (keeps the list short)

/// Draws the object-health list in the top-left corner of the screen.
pub fn draw_object_health(
    ctx: &egui::Context,
    base: &BaseState,
    build: &BuildConfig,
    cfg: Option<&BreachConfig>,
    player: Vec3,
) {
    let Some(cfg) = cfg else {
        return;
    };
    egui::Area::new(egui::Id::unique("rotland_object_health"))
        .fixed_pos(egui::pos2(12.0, 110.0)) // new: DECISIONS 2026-12-06 (under the top HUD line)
        .show(ctx, |ui| {
            ui.label("Object health (F1, R84)");
            let near = base.parts.iter().filter_map(|part| {
                cfg.kind_mult(&part.part)?;
                let dist = glam::Vec2::new(part.position.x - player.x, part.position.z - player.z).length();
                (dist <= LIST_RANGE_M).then_some((part, dist))
            });
            for (part, dist) in near.take(LIST_MAX) {
                let max = max_hp(build.get(&part.part).map_or(0.0, |d| d.hp), part.boards, cfg);
                let state = damage_state(part.hp, max, cfg);
                ui.label(format!(
                    "{}: {:.0}/{:.0} HP, boards {}, {:?}, {:.1} m",
                    cfg.part_name(&part.part),
                    part.hp,
                    max,
                    part.boards,
                    state,
                    dist
                ));
            }
        });
}
