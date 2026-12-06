use super::*;

/// `--boat=<spot>`: teleports to a lake picture spot (R49-01). Spawns no boat.
/// `--noise-demo`: one minimap ring of each kind near the player, aged 1 s so they show (R61-10).
pub(super) fn apply_noise_demo(actors: &mut ActorsState, session: &SessionState) {
    if !session.test_flags.noise_demo {
        return;
    }
    let Some(p) = actors.player_ctrl.as_ref() else {
        return;
    };
    let player_xz = Vec2::new(p.position.x, p.position.z);
    actors.noise_rings.push_demo(player_xz);
    actors.noise_rings.tick(1.0);
    log::info!("--noise-demo: 3 rings");
}
