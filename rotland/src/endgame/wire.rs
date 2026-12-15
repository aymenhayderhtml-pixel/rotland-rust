//! Endgame wiring (V10 P3): gathers the victory numbers from the running game once per game hour,
//! shows the ending screen and hands the unlocked legacy boons to a new game.
//! Wired in `app/frame_sim.rs` (step), `app/frame_ui/hud.rs` (draw) and `app/start_world/entities.rs`.

use std::path::Path;

use game::camp_upgrades::UpgradeLine;
use game::endgame::{start_boon, EndgameProgress, EndgameStats};

use crate::app::state::{PlaySide, WorldState};

/// Gathers the victory numbers now: main quest choice, reclaimed towns, camp tier, nests, bosses,
/// and the run stats for the ending screen.
pub fn gather(play: &PlaySide, world: &WorldState) -> (EndgameProgress, EndgameStats) {
    let mut progress = EndgameProgress::default();
    let mut kills = 0;
    if let Some(ps) = play.play.as_ref() {
        progress.story_choice = ps.main_quest.state().chosen().map(str::to_string);
        let l = ps.camp.levels();
        let tiers = [l.walls, l.guards, l.workshop, l.traders, l.gunsmith];
        let lines = [
            UpgradeLine::Walls,
            UpgradeLine::Guards,
            UpgradeLine::Workshop,
            UpgradeLine::Traders,
            UpgradeLine::Gunsmith,
        ];
        // The camp is at max tier when its lowest line is at the highest level of the lowest line's max.
        progress.camp_tier = tiers.iter().copied().min().unwrap_or(0);
        progress.camp_max_tier = lines
            .iter()
            .map(|line| ps.camp.upgrades_config.max_level(*line))
            .min()
            .unwrap_or(0);
        kills = ps.stats.kills();
        progress.reached_heart = ps.mystery.state().reached_heart;
    }
    let (destroyed, total) = play.nests.counts();
    progress.nests_destroyed = destroyed;
    progress.nests_total = total;
    progress.towns_reclaimed = play.reclaim.towns_reclaimed();
    progress.bosses_killed = world.bosses.as_ref().map_or(0, |b| b.killed_list().len() as u32);
    let stats = EndgameStats { days: play.clock.day.max(0) as u32, kills, towns: progress.towns_reclaimed };
    (progress, stats)
}

/// Once per game hour: gather the numbers and check the endings. Wired in `app/frame_sim.rs`.
pub fn step(play: &mut PlaySide, world: &WorldState) {
    let hour = play.clock.day as i64 * 24 + play.hour.floor() as i64;
    if !play.endgame.new_hour(hour) {
        return;
    }
    let (progress, stats) = gather(play, world);
    play.endgame.check(&progress, &stats);
}

/// The Hollow's heart opens the ending choice now (V3 W6): gathers the numbers and checks the endings.
pub fn open_choice(play: &mut PlaySide, world: &WorldState) {
    let (progress, stats) = gather(play, world);
    play.endgame.check(&progress, &stats);
}

/// Shows the next ending screen, if one waits. "Keep playing" closes it. Wired in `app/frame_ui/hud.rs`.
/// Also paints the Hollow's white fade over the whole screen (V3 W6).
pub fn draw(ctx: &egui::Context, play: &mut PlaySide) {
    let alpha = play.play.as_ref().map_or(0.0, |ps| ps.mystery.hollow_fade());
    if alpha > 0.0 {
        let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("hollow_fade"));
        let fill = egui::Color32::from_white_alpha((alpha * 255.0) as u8);
        ctx.layer_painter(layer).rect_filled(ctx.content_rect(), 0.0, fill);
    }
    let Some(screen) = play.endgame.current() else {
        return;
    };
    if rotland_ui::endgame_ui::draw_ending(ctx, &screen.title, &screen.text, &screen.stats, &screen.button) {
        play.endgame.dismiss();
    }
}

/// Once a world starts: reads the legacy file from the save folder. On a new game, the unlocked
/// boons go into the start kit, the XP bonus is set on the skills and true is returned when a
/// starter dog boon applied (the caller spawns it beside the player).
pub fn on_world_start(play: &mut PlaySide, save_dir: &Path, new_game: bool) -> bool {
    play.endgame.use_save_dir(save_dir);
    if !new_game {
        return false;
    }
    // V10 P3 RH: the New Game screen picks one boon; without a pick (old flow) all offers apply.
    let picked = play.endgame.take_next_boon();
    let offers: Vec<_> = match picked {
        Some(id) => play.endgame.boon_offers().into_iter().filter(|b| b.id == id).collect(),
        None => play.endgame.boon_offers(),
    };
    let Some(ps) = play.play.as_mut() else {
        return false;
    };
    let mut xp_percent = 0.0_f32;
    let mut dog = false;
    for def in &offers {
        let boon = start_boon(def);
        for (id, count) in &boon.items {
            let _ = ps.inventory.add(id, *count);
        }
        xp_percent += boon.xp_percent;
        dog |= boon.dog;
        ps.show_toast(format!("Legacy boon: {}", def.label));
    }
    ps.camp.skills.set_legacy_xp_bonus(xp_percent / 100.0);
    if !offers.is_empty() {
        ps.hotbar = game::items::Hotbar::new_game(&ps.inventory);
    }
    dog
}
