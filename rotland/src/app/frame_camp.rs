//! Camp progression, player profile stats, hints, map reveal, and farm synchronization.

use super::state::{ActorsState, AudioState, PlaySide, RenderState, SessionState, UiState, WorldState};

mod hints;
mod progress;
mod screens;
mod trees;

/// Updates player hints, profile stats, camp progression, overlays, map reveals, and farm growth.
pub fn update_camp_and_stats(
    dt: f32,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
    audio: &mut AudioState,
) {
    let _phase = engine::timing::PhaseScope::new("camp");
    let alive = !actors.combat.as_ref().is_some_and(|c| c.is_dead());
    let night = !(6.0..20.0).contains(&play.hour);
    let menu_open = ui.camp_ui.is_some()
        || ui.hub.is_some()
        || ui.gunsmith.is_some()
        || ui.mine_shop.is_some()
        || ui.menus.as_ref().is_some_and(|m| m.is_open());

    hints::update_hints(dt, world, actors, play, menu_open, alive);
    progress::update_profile_stats(world, actors, play, audio, night);
    progress::update_camp_progress(dt, world, actors, play, ui, session);
    progress::update_skill_overlays(actors, play, ui, dt);
    progress::update_map_and_farm(play, actors);

    // V10 N3: camp morale (roster sync, job speed, dawn night report) before jobs pay out
    crate::camp_morale_play::update(dt, play, actors);
    // V10 B6: camp jobs pay out once per game hour (ore to ingots, farm bonus, wall repair).
    crate::camp_jobs_play::update(play, actors);

    // V10-W2: base power: fuel, battery, floodlights and the power prompt.
    crate::power_play::update(dt, play, actors.player);

    // V10 S4: comfort at camp and the Rested buff (stamina regen and skill XP).
    crate::comfort_play::update(dt, &render.library, world, actors, play);

    super::frame_camp_nights::update_camp_nights(dt, world, actors, play, ui, session);

    if dt > 0.0 {
        render.fps += (1.0 / dt - render.fps) * (dt * 2.0).min(1.0);
    }

    screens::close_storage_screen(actors, ui);
    screens::close_gunsmith_when_far(actors, play, ui);
    screens::close_mine_shop_when_far(actors, play, ui);
    trees::update_falling_trees(world, dt);
}
