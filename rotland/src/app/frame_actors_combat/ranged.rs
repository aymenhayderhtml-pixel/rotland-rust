use super::*;

mod phases;
mod projectiles;

/// Handles throwable spears, bow draw/release, crossbow fire/reload, and active projectile stepping.
#[allow(clippy::too_many_arguments)]
pub(in crate::app) fn step_ranged_and_projectiles(
    input: &Input,
    dt: f32,
    dead: bool,
    downed: bool,
    in_car: bool,
    captured: bool,
    right_pressed: bool,
    reload_pressed: bool,
    cycle_ammo_pressed: bool,
    render: &mut RenderState,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    audio: &mut Option<audio::Audio>,
) {
    let (player_pos, first_person) = {
        let Some(p) = actors.player_ctrl.as_ref() else {
            return;
        };
        let Some(rig) = actors.camera_rig.as_ref() else {
            return;
        };
        (p.position, rig.is_first_person)
    };

    let mut ctx = phases::Ctx {
        input,
        dt,
        dead,
        downed,
        in_car,
        captured,
        right_pressed,
        reload_pressed,
        cycle_ammo_pressed,
        render,
        world,
        actors,
        play,
        audio,
        player_pos,
        first_person,
    };
    phases::step_spear(&mut ctx);
    phases::step_bow_or_crossbow(&mut ctx);
    projectiles::step_projectiles(&mut ctx);
}
