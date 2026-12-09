//! Prompt helpers for the car, motor boat and boat interactions.

use super::*;

/// The trunk prompt for a parked car and the car prompt within reach; returns the prompt and distance.
#[allow(clippy::too_many_arguments)]
pub(super) fn car_and_trunk_prompt(
    input: &Input,
    render: &RenderState,
    play_state: &mut crate::play::PlayState,
    actors: &mut ActorsState,
    ui: &mut UiState,
    audio: &mut Option<audio::Audio>,
    ppos: glam::Vec3,
    facing: glam::Vec3,
    pressed: bool,
    npc_none: bool,
    shopkeeper_none: bool,
) -> (Option<String>, f32) {
    let (car_prompt, car_dist) = parked_trunk_prompt(
        render,
        actors,
        ui,
        audio,
        ppos,
        facing,
        pressed,
        npc_none,
        shopkeeper_none,
    );
    let (car_prompt, car_dist) = drivable_car_prompt(
        input,
        play_state,
        actors,
        audio,
        ppos,
        facing,
        pressed,
        npc_none,
        car_prompt,
        car_dist,
    );
    // V1: a motorbike in reach shows its own prompt when no car does
    crate::bike_play::bike_prompt(
        input,
        play_state,
        actors,
        ppos,
        facing,
        pressed,
        npc_none,
        car_prompt,
        car_dist,
    )
}

/// The trunk prompt for the parked car behind the player.
#[allow(clippy::too_many_arguments)]
pub(super) fn parked_trunk_prompt(
    render: &RenderState,
    actors: &mut ActorsState,
    ui: &mut UiState,
    audio: &mut Option<audio::Audio>,
    ppos: glam::Vec3,
    facing: glam::Vec3,
    pressed: bool,
    npc_none: bool,
    shopkeeper_none: bool,
) -> (Option<String>, f32) {
    let mut car_prompt = None;
    let mut car_dist = f32::INFINITY;
    // The back of a parked car: E opens its trunk (Godot PlayerInteractor / TrunkScreen)
    if npc_none
        && shopkeeper_none
        && let Some(cars) = actors.cars.as_ref()
        && actors.riding.car_id().is_none()
        && let Some(id) = trunk_play::trunk_in_front(cars, ppos, facing, render.car_markers.trunk)
    {
        car_prompt = Some(storage_play::open_prompt(&StorageTarget::Car(id.clone())).to_string());
        car_dist = 2.5;
        if pressed {
            actors.open_trunk = Some(id);
            ui.hub = Some(hub_ui::HubUiState::new(hub_ui::HubScreen::Trunk));
            if let Some(a) = audio.as_mut() {
                a.play_at("car_door", ppos);
            }
        }
    }
    (car_prompt, car_dist)
}

/// The car prompt for a car in reach: drive, fuel, repair, or enter.
#[allow(clippy::too_many_arguments)]
pub(super) fn drivable_car_prompt(
    input: &Input,
    play_state: &mut crate::play::PlayState,
    actors: &mut ActorsState,
    audio: &mut Option<audio::Audio>,
    ppos: glam::Vec3,
    facing: glam::Vec3,
    pressed: bool,
    npc_none: bool,
    mut car_prompt: Option<String>,
    mut car_dist: f32,
) -> (Option<String>, f32) {
    if npc_none
        && car_prompt.is_none()
        && let Some(cars) = actors.cars.as_mut()
        && actors.riding.car_id().is_none()
        // Parked-car interaction matches drivable and wrecked cars (repairs can revive a wreck)
        && let Some(car) = cars
            .live_cars()
            .filter(|c| c.body.position.distance(ppos) < 3.5)
            .min_by(|a, b| {
                a.body
                    .position
                    .distance(ppos)
                    .total_cmp(&b.body.position.distance(ppos))
            })
    {
        let id = car.id.clone();
        car_dist = car.body.position.distance(ppos);
        let can_drive = cars.get(&id).is_some_and(|c| !c.condition.is_wrecked());
        let can_fuel = can_drive
            && play_state.inventory.has("fuel_can", 1)
            && cars.get(&id).is_some_and(|c| c.tank.fraction() < 1.0);
        let can_repair = play_state.inventory.has("scrap_metal", 1)
            && cars.get(&id).is_some_and(|c| c.condition.fraction() < 1.0);
        let (hp, max_hp) = cars
            .get(&id)
            .map(|c| (c.condition.current(), c.condition.max()))
            .unwrap_or((0.0, 300.0));
        let mut prompt = String::new();
        if can_drive {
            prompt.push_str(&format!("[E] Drive  (Car {hp:.0}/{max_hp:.0})"));
            if can_fuel {
                prompt.push_str("   [F] Pour in fuel");
            }
            if can_repair {
                prompt.push_str("   [T] Repair");
            }
        } else if can_repair {
            prompt.push_str(&format!("Wrecked (Car {hp:.0}/{max_hp:.0}): [T] Repair (scrap metal)"));
        } else {
            prompt.push_str(&format!("Wrecked (Car {hp:.0}/{max_hp:.0}, needs scrap metal to repair)"));
        }
        car_prompt = Some(prompt);
        if input.pressed(KeyCode::KeyF) && can_fuel && cars.refuel(&id, &mut play_state.inventory) {
            play_state.show_toast("Poured in 10 litres".into());
            play_state.hotbar.on_inventory_changed(&play_state.inventory);
        }
        if input.pressed(KeyCode::KeyT) && can_repair && cars.repair(&id, &mut play_state.inventory) {
            let mech_xp = play_state.camp.skills.perks().xp_rewards().vehicle_repair;
            play_state.camp.skills.add_xp("mechanics", mech_xp);
            play_state.show_toast("Repaired 4x4 (+50 HP)".into());
            play_state.hotbar.on_inventory_changed(&play_state.inventory);
        }
        if pressed && can_drive && let Some(entered) = cars.try_enter(ppos, facing) {
            actors.riding = game::Riding::Car(entered);
            actors.car_camera.activate();
            if let Some(a) = audio.as_mut() {
                a.play_at("car_door", ppos);
            }
            play_state.show_toast(
                "W/S drive, A/D steer, Space handbrake, L lights, H horn, V camera, E exit".into(),
            );
            car_prompt = None;
            car_dist = f32::INFINITY;
        }
    }
    (car_prompt, car_dist)
}

/// The motor boat prompt: repair, fuel, and hold-to-open.
#[allow(clippy::too_many_arguments)]
pub(super) fn motor_boat_prompt(
    input: &Input,
    ppos: glam::Vec3,
    lake: Option<&world::LakeLayout>,
    actors: &mut ActorsState,
    play_state: &mut crate::play::PlayState,
    npc_none: bool,
    pressed: bool,
    car_prompt: &mut Option<String>,
    car_dist: &mut f32,
) -> (Option<String>, bool) {
    let mut motor_prompt: Option<String> = None;
    let mut motor_used_e = false;
    if car_prompt.is_none() && npc_none && actors.riding.is_none()
        && let (Some(lake), Some(bw)) = (lake, actors.boats.as_mut())
    {
        let keys = boat_repair::MotorKeys {
            interact: pressed,
            repair: input.pressed(KeyCode::KeyT),
            fuel: input.pressed(KeyCode::KeyF),
        };
        let names = |id: &str| {
            play_state
                .items
                .get(id)
                .map(|d| d.name.to_lowercase())
                .unwrap_or_else(|| id.replace('_', " "))
        };
        let xz = glam::Vec2::new(ppos.x, ppos.z);
        let out = boat_repair::motor_interact(bw, &mut play_state.inventory, &names, lake, xz, keys);
        *car_dist = out.distance.min(*car_dist);
        motor_prompt = out.prompt;
        motor_used_e = out.bag_changed;
        if out.repaired {
            let mech_xp = play_state.camp.skills.perks().xp_rewards().vehicle_repair;
            play_state.camp.skills.add_xp("mechanics", mech_xp);
        }
        if out.bag_changed {
            play_state.hotbar.on_inventory_changed(&play_state.inventory);
        }
        if let Some(t) = out.toast {
            play_state.show_toast(t);
        }
    }
    (motor_prompt, motor_used_e)
}

/// Rowing and motor boats: get in, get out, and the motor hold; returns whether the hold is active.
#[allow(clippy::too_many_arguments)]
pub(super) fn boat_enter_prompt(
    input: &Input,
    dt: f32,
    ppos: glam::Vec3,
    pressed: bool,
    lake: Option<&world::LakeLayout>,
    actors: &mut ActorsState,
    play_state: &mut crate::play::PlayState,
    ui: &mut UiState,
    npc_none: bool,
    mut motor_prompt: Option<String>,
    motor_used_e: bool,
    car_prompt: &mut Option<String>,
    car_dist: &mut f32,
) -> bool {
    let mut boat_hold_active = false;
    if car_prompt.is_none() && npc_none && actors.riding.car_id().is_none() {
        if actors.riding.boat_id().is_some() {
            *car_prompt = Some("[E] Get out of boat".to_string());
        } else if let (Some(lake), Some(bw)) = (lake, actors.boats.as_mut()) {
            let cfg = *bw.cfg();
            let xz = glam::Vec2::new(ppos.x, ppos.z);
            if let Some(i) = boat_ride::nearest_in_reach(&bw.boats, lake, xz, &cfg, &bw.motor) {
                let boat = bw.boats[i].clone();
                let dist = boat.pos.distance(xz);
                // The motor boat's hold (R61-13): a repaired motor boat within holdReachM. Hold E opens it,
                // a tap gets in (the tap waits for the release, so a hold never boards first).
                let hold_ok = BoatKind::of(&boat.id) == BoatKind::Motor
                    && !bw.motor.is_wrecked()
                    && can_open_hold(dist, bw.hold_cfg().reach_m, false);
                let event = if hold_ok && !ui.screen_open() {
                    boat_hold_active = true;
                    bw.e_hold.step(input.held(ui.keys.interact), dt, storage_hold::hold_seconds())
                } else {
                    bw.e_hold.reset();
                    HoldEvent::Idle
                };
                if event == HoldEvent::Open {
                    let key = StorageTarget::Boat(MOTOR_BOAT_ID.to_string()).key();
                    storage_play::open_screen(key, &mut actors.open_trunk, &mut ui.hub);
                    ui.e_used = true;
                }
                let mut text = if hold_ok { "[E] Get in boat   [hold E] Boat hold" } else { "[E] Get in boat" }.to_string();
                if let Some(extra) = motor_prompt.take() {
                    text = format!("{text}   {extra}");
                }
                *car_prompt = Some(text);
                *car_dist = dist;
                let enter = if hold_ok { event == HoldEvent::Tap } else { pressed };
                if enter
                    && !motor_used_e
                    && let Some(p) = actors.player_ctrl.as_mut()
                    && let Some(riding) = boat_ride::riding_after_enter(&actors.riding, &boat.id)
                {
                    let water = bw.float_for(&boat, lake);
                    let (seat, yaw) = crate::boat_world::motor_rider::seat_and_yaw(&boat, bw, water);
                    p.position = seat;
                    p.yaw = yaw;
                    p.velocity = glam::Vec3::ZERO;
                    actors.riding = riding;
                    play_state.show_toast("W/S drive or row, A/D steer, E get out".into());
                    *car_prompt = None;
                    *car_dist = f32::INFINITY;
                }
            } else {
                *car_prompt = motor_prompt.take();
            }
        }
    }
    boat_hold_active
}
