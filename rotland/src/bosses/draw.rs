//! Boss HUD bar: the top-of-screen health bar while the mine boss is within range.

use engine::egui;
use glam::Vec3;

use crate::app::state::WorldState;
use crate::zombies::Zombies;

/// Draws the boss bar for the places wired so far (the mine).
pub fn draw(ctx: &egui::Context, world: &WorldState, z: Option<&Zombies>, player: Vec3) {
    let (Some(rt), Some(z)) = (world.bosses.as_ref(), z) else {
        return;
    };
    if let Some((name, frac)) = rt.hud_bar(z, "mine", player) {
        rotland_ui::hud::boss_bar::draw(ctx, name, frac);
    }
}
