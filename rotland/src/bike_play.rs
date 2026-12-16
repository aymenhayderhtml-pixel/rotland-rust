//! Motorbike play (V1): spawn, the E prompt, driving input, the per-frame step and the crash.
//!
//! The car code stays as it is; the bike borrows its pieces (fuel, health, input, the seated
//! rider pose, the chase camera and the prompt style).

use engine::Input;
use glam::Vec3;
use winit::keyboard::KeyCode;

use crate::app::state::{ActorsState, AudioState, PlaySide, SessionState, UiState, WorldState};
use crate::play::PlayState;

/// Places the starter bikes near the first settlements (`data/motorbike.json` `spawn`).
pub fn spawn_bikes(actors: &mut ActorsState, world_gen: &world::WorldGenerator) {
    let sites = world_gen.settlements();
    if sites.is_empty() {
        return;
    }
    let Some(bikes) = actors.bikes.as_mut() else {
        return;
    };
    let cfg = bikes.config.clone();
    for i in 0..cfg.spawn.count {
        let id = format!("bike_{i}");
        if bikes.has_bike(&id) {
            continue;
        }
        let site = &sites[i % sites.len()];
        let row = i / sites.len();
        let off = cfg.spawn.offset;
        let local =
            site.center + site.local(off[0] + row as f32 * cfg.spawn.spacing_m, 0.0, off[1]);
        let y = world_gen.height(local.x, local.z) + 0.05;
        let paint = cfg.spawn_paint(i).to_string();
        let fuel = cfg.fuel_litres * cfg.spawn.fuel_fraction;
        let health = cfg.health;
        bikes.spawn_bike(
            &id,
            &paint,
            Vec3::new(local.x, y, local.z),
            site.yaw,
            fuel,
            health,
        );
    }
}

/// The E prompt for a bike in reach (ride, pour fuel, repair) and getting on.
#[allow(clippy::too_many_arguments)]
pub fn bike_prompt(
    input: &Input,
    play_state: &mut PlayState,
    actors: &mut ActorsState,
    ppos: Vec3,
    facing: Vec3,
    pressed: bool,
    npc_none: bool,
    mut prompt: Option<String>,
    mut dist: f32,
) -> (Option<String>, f32) {
    if !npc_none || prompt.is_some() || !actors.riding.is_none() {
        return (prompt, dist);
    }
    let Some(bikes) = actors.bikes.as_mut() else {
        return (prompt, dist);
    };
    let Some(id) = bikes
        .nearest_in_reach(ppos, facing, game::ENTER_REACH_M)
        .map(|b| b.id.clone())
    else {
        return (prompt, dist);
    };
    let Some(bike) = bikes.get(&id) else {
        return (prompt, dist);
    };
    let can_ride = !bike.condition.is_wrecked();
    let can_fuel =
        can_ride && play_state.inventory.has("fuel_can", 1) && bike.tank.fraction() < 1.0;
    let can_repair = play_state.inventory.has("scrap_metal", 1) && bike.condition.fraction() < 1.0;
    let (hp, max_hp) = (bike.condition.current(), bike.condition.max());
    let bike_dist = ppos.distance(bike.position());
    let mut text = if can_ride {
        format!("[E] Ride bike ({hp:.0}/{max_hp:.0})")
    } else if can_repair {
        format!("Wrecked bike ({hp:.0}/{max_hp:.0}): [T] Repair (scrap metal)")
    } else {
        format!("Wrecked bike ({hp:.0}/{max_hp:.0}, needs scrap metal to repair)")
    };
    if can_ride && can_fuel {
        text.push_str("   [F] Pour in fuel");
    }
    if can_ride && can_repair {
        text.push_str("   [T] Repair");
    }
    prompt = Some(text);
    dist = bike_dist;
    if input.pressed(KeyCode::KeyF) && can_fuel && bikes.refuel(&id, &mut play_state.inventory) {
        play_state.show_toast("Poured in 10 litres".into());
        play_state
            .hotbar
            .on_inventory_changed(&play_state.inventory);
    }
    if input.pressed(KeyCode::KeyT) && can_repair && bikes.repair(&id, &mut play_state.inventory) {
        play_state.show_toast("Repaired the bike (+50 HP)".into());
        play_state
            .hotbar
            .on_inventory_changed(&play_state.inventory);
    }
    let entered = if pressed && can_ride {
        bikes.try_enter(ppos, facing)
    } else {
        None
    };
    if let Some(entered) = entered {
        let yaw = actors.player_ctrl.as_ref().map_or(0.0, |p| p.yaw);
        if let Some(bikes) = actors.bikes.as_mut() {
            bikes.start_mount(ppos, yaw);
        }
        actors.riding = game::Riding::Bike(entered);
        actors.car_camera.activate();
        play_state.show_toast("W/S throttle, A/D steer, Space brake, V camera, E get off".into());
        prompt = None;
        dist = f32::INFINITY;
    }
    (prompt, dist)
}

/// The keys while riding: E gets off, W/S throttle, A/D steer, Space brake, V camera.
#[allow(clippy::too_many_arguments)]
pub fn drive_or_exit_bike(
    input: &Input,
    dt: f32,
    actions: &game::Actions,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
    audio: &mut Option<audio::Audio>,
) {
    let Some(id) = actors.riding.bike_id().map(str::to_string) else {
        // The player got into something else: a bike left "ridden" parks itself
        if let Some(bikes) = actors.bikes.as_mut()
            && let Some(stale) = bikes.ridden_bike_id.clone()
        {
            if let Some(bike) = bikes.get_mut(&stale) {
                bike.set_driven(false);
            }
            bikes.ridden_bike_id = None;
        }
        return;
    };
    let pressed = input.pressed(ui.keys.interact) && ui.hub.is_none() && ui.camp_ui.is_none();
    // Climbing on: no keys and no E until the mount ends (V1 mount)
    if step_mount(dt, actors, &id) {
        actors.car_input = game::CarInput::default();
        return;
    }
    let mut exit_spot = None;
    if pressed && let Some(bikes) = actors.bikes.as_mut() {
        exit_spot = bikes
            .dismount(|x, z| world.height(x, z))
            .map(|(_, spot)| spot);
    }
    if let Some(spot) = exit_spot {
        actors.riding = game::Riding::None;
        if let Some(p) = actors.player_ctrl.as_mut() {
            p.position = spot + Vec3::Y * 0.1;
            p.velocity = Vec3::ZERO;
        }
        actors.car_camera.deactivate();
        ui.e_used = true;
        if let Some(a) = audio.as_mut() {
            a.play_at("car_door", spot);
        }
        return;
    }
    // Seated: the keys drive the bike and the player sits on it
    if let Some(bike) = actors.bikes.as_ref().and_then(|b| b.get(&id)) {
        let seat = bike.position() + Vec3::Y * 0.3;
        let yaw = bike.yaw();
        if let Some(p) = actors.player_ctrl.as_mut() {
            p.position = seat;
            p.velocity = Vec3::ZERO;
            p.yaw = yaw;
        }
        actors.car_input = game::CarInput {
            throttle: -actions.move_vec.y,
            brake: if input.held(KeyCode::Space) { 1.0 } else { 0.0 },
            steer: actions.move_vec.x,
            handbrake: input.held(KeyCode::Space),
            ..Default::default()
        };
        let yaw_diff = actors.camera_rig.as_ref().map(|rig| {
            (yaw - rig.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI
        });
        if !actors.car_camera.is_active() {
            actors.car_camera.activate();
        }
        actors
            .car_camera
            .orbit(glam::Vec2::new(actions.look_delta.0, actions.look_delta.1));
        if let Some(yaw) = session.test_car_yaw {
            actors.car_camera.set_orbit_yaw(yaw);
        }
        if input.pressed(KeyCode::KeyV) && ui.hub.is_none() && ui.camp_ui.is_none() {
            let mode = actors.car_camera.cycle_mode();
            if let Some(play_state) = play.play.as_mut() {
                play_state.show_toast(format!("Camera: {}", mode.label()));
            }
        }
        if actions.look_delta.0.abs() < 0.01
            && let (Some(diff), Some(rig)) = (yaw_diff, actors.camera_rig.as_mut())
        {
            rig.yaw += diff * (dt * 2.5).min(1.0);
        }
        ui.e_used = input.pressed(ui.keys.interact) || ui.e_used;
    }
}

/// Runs the getting-on timer and puts the rider on the path to the seat. True while it runs.
fn step_mount(dt: f32, actors: &mut ActorsState, id: &str) -> bool {
    let Some(bikes) = actors.bikes.as_mut() else {
        return false;
    };
    let Some(mut mount) = bikes.mount else {
        return false;
    };
    let Some(bike) = bikes.get(id) else {
        return false;
    };
    let seat = bike.position() + Vec3::Y * game::SEAT_LIFT_M;
    let bike_yaw = bike.yaw();
    let arc = bikes.config.mount_arc_m;
    let done = mount.tick(dt);
    bikes.mount = if done { None } else { Some(mount) };
    if let Some(p) = actors.player_ctrl.as_mut() {
        p.position = game::mount_position(mount.from, seat, mount.progress(), arc);
        p.velocity = Vec3::ZERO;
        p.yaw = game::mount_yaw(mount.from_yaw, bike_yaw, mount.progress());
    }
    !done
}

/// The camera target of the ridden bike (the same chase camera as the car).
pub fn camera_target(actors: &ActorsState) -> Option<(Vec3, glam::Quat, f32, u128)> {
    actors.bikes.as_ref()?.camera_target()
}

/// One frame of the bikes (called from the car sim step).
pub fn step_bikes(
    dt: f32,
    actors: &mut ActorsState,
    world: &WorldState,
    play: &mut PlaySide,
    audio: &mut AudioState,
) {
    let input = actors.car_input;
    let mut crash = None;
    {
        let Some(bikes) = actors.bikes.as_mut() else {
            return;
        };
        let cfg = bikes.config.clone();
        bikes.update(dt, &input, |x, z| world.height(x, z));
        let Some(id) = actors.riding.bike_id() else {
            return;
        };
        let Some(bike) = bikes.get(id) else {
            return;
        };
        // A solid right ahead at speed: fall off above the crash speed, a bump below it
        let hit = bike.speed_kmh() > 1.0
            && world
                .physics
                .raycast(bike.position() + Vec3::Y * 0.9, bike.forward(), 1.6)
                .is_some();
        if hit {
            let speed = bike.speed_kmh();
            if game::crash_hard(speed, &cfg.motion_config()) {
                crash = bikes.crash_ridden(|x, z| world.height(x, z));
            } else if let Some(bike) = bikes.get_mut(id) {
                bike.bump();
            }
        }
    }
    if let Some((spot, impact)) = crash {
        actors.riding = game::Riding::None;
        if let Some(p) = actors.player_ctrl.as_mut() {
            p.position = spot + Vec3::Y * 0.1;
            p.velocity = Vec3::ZERO;
        }
        actors.car_camera.deactivate();
        actors.car_camera.add_shake(0.6);
        if let Some(play_state) = play.play.as_mut() {
            play_state.show_toast(format!("Crashed the bike ({impact:.0} km/h)"));
        }
        if let Some(a) = audio.audio.as_mut() {
            a.play_at("car_impact", spot);
        }
    }
}

/// Death or knockdown while riding gets the rider off the bike.
pub fn eject_if_incapacitated(actors: &mut ActorsState, world: &WorldState) {
    if actors.riding.bike_id().is_none() {
        return;
    }
    let spot = actors
        .bikes
        .as_mut()
        .and_then(|b| b.dismount(|x, z| world.height(x, z)))
        .map(|(_, spot)| spot);
    actors.riding = game::Riding::None;
    actors.car_camera.deactivate();
    if let (Some(spot), Some(p)) = (spot, actors.player_ctrl.as_mut()) {
        p.position = spot + Vec3::Y * 0.1;
        p.velocity = Vec3::ZERO;
    }
}
