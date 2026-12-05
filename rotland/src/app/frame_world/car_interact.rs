//! Car prompts for one frame: drive a car in reach, pour fuel, repair a wreck, or open a parked car's trunk.

use engine::Input;
use winit::keyboard::KeyCode;

use super::super::state::{ActorsState, PlaySide, RenderState, UiState};
use super::focus::Focus;
use crate::{boat_ride, boat_world::motor_repair_ui as boat_repair, hub_ui, storage_play, trunk_play};
use game::storage::StorageTarget;

/// The car prompt (and the distance to it) for this frame; leaves the NPC unset when a car prompt shows.
pub(super) fn car_block(
    input: &Input,
    render: &RenderState,
    play: &mut PlaySide,
    actors: &mut ActorsState,
    ui: &mut UiState,
    audio: &mut Option<audio::Audio>,
    focus: &mut Focus,
    lake: Option<&world::LakeLayout>,
) {
    let ppos = focus.ppos;
    let facing = focus.facing;
    let pressed = focus.pressed;
    let npc = focus.npc.take();
    let shopkeeper = focus.shopkeeper.take();
    if let Some(play_state) = play.play.as_mut() {
        // A car within reach: E drives it; with a fuel can, F pours it in (Godot CarDriver / CarFuel)
        let mut car_prompt = None;
        let mut car_dist = f32::INFINITY;
        // The back of a parked car: E opens its trunk (Godot PlayerInteractor / TrunkScreen)
        if npc.is_none()
            && shopkeeper.is_none()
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
        if let (None, None, Some(cars)) = (&npc, &car_prompt, actors.cars.as_mut())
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
        // Motor boat (R50-06a): E repairs the wreck; T repairs it once fixed; F pours a fuel can in.
        // Its prompt is kept apart so it never blocks getting in (R50-06b1).
        let mut motor_prompt: Option<String> = None;
        let mut motor_used_e = false;
        if car_prompt.is_none() && npc.is_none() && actors.riding.is_none()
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
            car_dist = out.distance.min(car_dist);
            motor_prompt = out.prompt;
            motor_used_e = out.bag_changed;
            if out.bag_changed {
                play_state.hotbar.on_inventory_changed(&play_state.inventory);
            }
            if let Some(t) = out.toast {
                play_state.show_toast(t);
            }
        }
        // Rowing and motor boats (R49-06b, R50-06b1): no car prompt, no NPC; E gets in; riding shows the
        // get-out prompt. E used for a motor repair does not also get in.
        if car_prompt.is_none() && npc.is_none() && actors.riding.car_id().is_none() {
            if actors.riding.boat_id().is_some() {
                car_prompt = Some("[E] Get out of boat".to_string());
            } else if let (Some(lake), Some(bw)) = (lake, actors.boats.as_ref()) {
                let cfg = *bw.cfg();
                let xz = glam::Vec2::new(ppos.x, ppos.z);
                if let Some(i) = boat_ride::nearest_in_reach(&bw.boats, lake, xz, &cfg, &bw.motor) {
                    let mut text = "[E] Get in boat".to_string();
                    if let Some(extra) = motor_prompt.take() {
                        text = format!("{text}   {extra}");
                    }
                    car_prompt = Some(text);
                    car_dist = bw.boats[i].pos.distance(xz);
                    if pressed && !motor_used_e && let Some(p) = actors.player_ctrl.as_mut() {
                        let boat = bw.boats[i].clone();
                        if let Some(riding) = boat_ride::riding_after_enter(&actors.riding, &boat.id) {
                            let water = bw.float_for(&boat, lake);
                            let (seat, yaw) = crate::boat_world::motor_rider::seat_and_yaw(&boat, bw, water);
                            p.position = seat;
                            p.yaw = yaw;
                            p.velocity = glam::Vec3::ZERO;
                            actors.riding = riding;
                            play_state.show_toast("W/S drive or row, A/D steer, E get out".into());
                            car_prompt = None;
                            car_dist = f32::INFINITY;
                        }
                    }
                } else {
                    car_prompt = motor_prompt.take();
                }
            }
        }
        let npc = if car_prompt.is_some() { None } else { npc };
        focus.car_prompt = car_prompt;
        focus.car_dist = car_dist;
        focus.npc = npc;
        focus.shopkeeper = shopkeeper;
    }
}
