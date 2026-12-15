//! Boss HUD bar: the top-of-screen health bar while a boss is within range.

use engine::egui;
use glam::Vec3;

use crate::app::state::WorldState;
use crate::zombies::Zombies;

/// Every place with a boss (one bar shows at a time: the first boss in range).
const PLACES: &[&str] = &["stadium", "mine", "hospital", "bunker", "lord"];

/// Draws the boss bar of whichever boss is in range.
pub fn draw(ctx: &egui::Context, world: &WorldState, z: Option<&Zombies>, player: Vec3) {
    let (Some(rt), Some(z)) = (world.bosses.as_ref(), z) else {
        return;
    };
    for place in PLACES {
        if let Some((name, frac)) = rt.hud_bar(z, place, player) {
            rotland_ui::hud::boss_bar::draw(ctx, name, frac);
            return;
        }
    }
}
