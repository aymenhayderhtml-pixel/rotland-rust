//! R87 gore wiring. `sync_limb_flag` runs before the shots and bites of the frame, so the Gore
//! setting is already right for the first hit. `update_gore` plays the blood puff of each limb that
//! came off. The rules are in `game::gore`; the state in `zombies/gore_state.rs`.

use super::state::{ActorsState, RenderState, SessionState, UiState};

/// Copies the Gore setting (and the scene's `setup.gore = low`) to the zombies.
pub fn sync_limb_flag(actors: &mut ActorsState, ui: &UiState, session: &SessionState) {
    if let Some(z) = actors.zombies.as_mut() {
        let setting_normal = ui.menus.as_ref().is_none_or(|m| m.settings.gore_limbs());
        z.gore.limb_loss = setting_normal && !session.test_flags.gore_low;
    }
}

/// Plays the puffs of limbs that came off this frame.
pub(super) fn update_gore(render: &mut RenderState, actors: &mut ActorsState) {
    let Some(z) = actors.zombies.as_mut() else {
        return;
    };
    let preset = z.gore.cfg.puff_particle_preset.clone();
    for ev in z.take_gore_events() {
        render.particle_fx.on_puff(&preset, ev.pos, ev.dir);
    }
}
