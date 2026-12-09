//! Per-frame camp nights orchestration: rhythm, spawning, wall damage, breach, defence inputs,
//! attacker S15 tactics, and pile-up climbing.

use game::camp_nights::SiegeSide;
use game::horde_tactics::CampSide;
use game::zombie::ZombieState;

use super::state::{ActorsState, PlaySide, SessionState, UiState, WorldState};

mod assault;
mod phases;

/// Re-issues `BangAt` only when the attacker is idle, wandering, or eating.
fn should_reissue(state: ZombieState) -> bool {
    matches!(
        state,
        ZombieState::Idle | ZombieState::Wander | ZombieState::Eat
    )
}

fn to_camp_side(side: SiegeSide) -> CampSide {
    CampSide::from_index(side.index())
}

/// Steps camp nights once per frame, updates sector defences, spawns night/yard attackers,
/// steps wall pile-ups, applies wall damage, and sends tactical orders.
pub(super) fn update_camp_nights(
    dt: f32,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
) {
    let Some(site) = world
        .world_gen
        .as_ref()
        .and_then(|g| g.settlements().first())
        .cloned()
    else {
        return;
    };
    let (Some(play_state), Some(zombies)) = (play.play.as_mut(), actors.zombies.as_mut()) else {
        return;
    };

    // V10-W3: running generators and gunfire at the camp feed the Blood Moon heat.
    let generators_running = play.power.frame.input_w > 0.0;
    let gunshots = play_state.last_shot.shots_fired;
    play_state.camp.nights.set_heat(generators_running, gunshots);

    phases::force_test_night(session, play_state, play.clock.day, play.hour);

    let setup = phases::update_defences(
        play_state,
        zombies,
        &site,
        actors.camp_npcs.as_ref(),
        &play.team.figures,
        &play.build_mode.base.parts,
    );

    let out = phases::tick_night(
        play_state,
        zombies,
        &site,
        dt,
        play.clock.day,
        play.hour,
        actors.player,
        &setup,
    );

    if out.wall_damage > 0.0 {
        play_state.camp.upgrades.damage_walls(out.wall_damage);
    }

    assault::handle_events(
        out.events,
        play_state,
        zombies,
        ui,
        &site,
        &setup,
        &world.physics,
    );

    assault::step_piles(
        play_state,
        zombies,
        world.world_gen.as_deref(),
        &site,
        actors.player,
        dt,
        &setup,
    );

    assault::send_orders(
        play_state,
        zombies,
        actors.player,
        &site,
        &setup,
        out.orders,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn night_wiring_reissue_allows_idle_wander_eat_only() {
        assert!(should_reissue(ZombieState::Idle));
        assert!(should_reissue(ZombieState::Wander));
        assert!(should_reissue(ZombieState::Eat));

        assert!(!should_reissue(ZombieState::Investigate));
        assert!(!should_reissue(ZombieState::Chase));
        assert!(!should_reissue(ZombieState::Attack));
        assert!(!should_reissue(ZombieState::Dead));
        assert!(!should_reissue(ZombieState::Scream));
        assert!(!should_reissue(ZombieState::Bang));
    }
}
