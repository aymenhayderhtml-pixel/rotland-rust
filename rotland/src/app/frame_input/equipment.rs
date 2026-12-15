//! Hand equipment: putting a weapon or tool in hand and using consumables.

use glam::Vec3;

use super::super::state::{ActorsState, PlaySide, RenderState, WorldState, weapon_model_name};
use crate::play;

/// Puts a weapon in hand (or empties it): the swing uses its numbers, the model shows in the hand.
pub fn apply_hand(
    change: play::HandChange,
    render: &mut RenderState,
    play: &mut PlaySide,
    actors: &mut ActorsState,
    world: &WorldState,
) {
    let def = match change {
        play::HandChange::Weapon(def) => def,
        play::HandChange::ToggleFlashlight => {
            render.flashlight_on = !render.flashlight_on;
            return;
        }
        play::HandChange::ToggleNightVision => {
            toggle_night_vision(play);
            return;
        }
        play::HandChange::UseAdrenaline => {
            use_adrenaline(play, actors);
            return;
        }
        play::HandChange::StartSurgery => {
            start_surgery(play);
            return;
        }
        play::HandChange::RepairCarParts => {
            repair_car_parts(play, actors);
            return;
        }
        play::HandChange::Tool(id) => {
            tool_in_hand(id, render, play, actors);
            return;
        }
        play::HandChange::PlaceCampfire => {
            place_campfire(play, actors, world);
            return;
        }
        play::HandChange::PlaceClaimFlag => {
            place_claim_flag(play, actors, world);
            return;
        }
        play::HandChange::PlaceRaft(kind) => {
            crate::rafts::place::place_raft(play, actors, world, kind);
            return;
        }
        play::HandChange::Health(amount) => {
            apply_health(amount, actors);
            return;
        }
    };
    render.pending_weapon_model = Some(def.as_ref().and_then(weapon_model_name));
    // Guns go to the shooting system, everything else to the melee swing
    let is_gun = def.as_ref().is_some_and(|d| d.is_gun());
    if let Some(play_state) = play.play.as_mut() {
        play_state.gun = if is_gun { def.clone() } else { None };
    }
    if let Some(c) = actors.combat.as_mut() {
        c.set_weapon(if is_gun { None } else { def });
    }
}

/// Turns night vision on or off (with battery messages).
fn toggle_night_vision(play: &mut PlaySide) {
    if let Some(play_state) = play.play.as_mut() {
        let on = play_state
            .night_vision
            .toggle(&mut play_state.inventory, &play_state.boosts_cfg.night_vision);
        play_state.hotbar.on_inventory_changed(&play_state.inventory);
        play_state.show_toast(if on {
            "Night vision ON".into()
        } else if play_state.night_vision.charge > 0.0 {
            "Night vision OFF".into()
        } else {
            "Night vision: no battery".into()
        });
    }
}

/// Uses an adrenaline shot: revives a downed player, or gives free sprint.
fn use_adrenaline(play: &mut PlaySide, actors: &mut ActorsState) {
    if let Some(play_state) = play.play.as_mut() {
        if actors.downed.is_down() {
            if play_state.inventory.remove("adrenaline_shot", 1)
                && game::adrenaline_revive(&mut actors.downed.machine)
            {
                if let Some(c) = actors.combat.as_mut() {
                    c.health.revive(Some(actors.downed.machine.config().revive_health));
                }
                let med_xp = play_state.camp.skills.perks().xp_rewards().medical_item;
                play_state.camp.skills.add_xp("medicine", med_xp);
                play_state.hotbar.on_inventory_changed(&play_state.inventory);
                play_state.show_toast("Revived with adrenaline!".into());
            }
        } else if play_state.inventory.remove("adrenaline_shot", 1) {
            play_state.boosts.start_adrenaline(&play_state.boosts_cfg.adrenaline_shot);
            let med_xp = play_state.camp.skills.perks().xp_rewards().medical_item;
            play_state.camp.skills.add_xp("medicine", med_xp);
            play_state.hotbar.on_inventory_changed(&play_state.inventory);
            play_state.show_toast("Adrenaline: free sprint!".into());
        }
    }
}

/// Starts the surgery kit timer.
fn start_surgery(play: &mut PlaySide) {
    if let Some(play_state) = play.play.as_mut() {
        let secs = play_state.boosts_cfg.surgery_kit.use_seconds;
        if play_state.surgery.start(secs) {
            play_state.show_toast(format!("Using surgery kit ({secs:.0}s)..."));
        }
    }
}

/// Repairs the nearest car with parts from the inventory.
fn repair_car_parts(play: &mut PlaySide, actors: &mut ActorsState) {
    if let (Some(play_state), Some(cars), Some(p)) = (
        play.play.as_mut(),
        actors.cars.as_mut(),
        actors.player_ctrl.as_ref(),
    ) && let Some(car) = cars
        .live_cars()
        .filter(|c| c.body.position.distance(p.position) < 3.5) // moved: frame_world.rs car prompt distance
        .min_by(|a, b| {
            a.body
                .position
                .distance(p.position)
                .total_cmp(&b.body.position.distance(p.position))
        })
    {
        let car_id = car.id.clone();
        if cars.repair_with_parts(&car_id, &mut play_state.inventory) {
            let mech_xp = play_state.camp.skills.perks().xp_rewards().vehicle_repair;
            play_state.camp.skills.add_xp("mechanics", mech_xp);
            play_state.hotbar.on_inventory_changed(&play_state.inventory);
            play_state.show_toast("Car repaired with parts!".into());
        }
    }
}

/// Shows a holdable tool in hand (it is not a melee or gun weapon).
fn tool_in_hand(
    id: String,
    render: &mut RenderState,
    play: &mut PlaySide,
    actors: &mut ActorsState,
) {
    // A holdable tool (fishing rod) is shown in hand; it is not a melee or gun weapon
    render.pending_weapon_model = Some(Some(id));
    if let Some(play_state) = play.play.as_mut() {
        play_state.gun = None;
    }
    if let Some(c) = actors.combat.as_mut() {
        c.set_weapon(None);
    }
}

/// Places a campfire 1.5 m in front on flat ground, away from other fires.
fn place_campfire(play: &mut PlaySide, actors: &mut ActorsState, world: &WorldState) {
    // Godot CampfirePlacer: 1.5 m in front on flat ground, away from other fires
    if let (Some(play_state), Some(p)) = (play.play.as_mut(), actors.player_ctrl.as_ref()) {
        let facing = game::yaw_forward(p.yaw);
        let physics = &world.physics;
        let ground = |spot: Vec3| {
            physics
                .raycast(spot + Vec3::Y * 3.0, Vec3::NEG_Y, 6.0)
                .map(|h| (h.point, h.normal))
        };
        let text = match play_state.camp.campfires.place(
            p.position,
            facing,
            Some(&mut play_state.inventory),
            ground,
        ) {
            Ok(_) => "Campfire placed".to_string(),
            Err(e) => e.message().to_string(),
        };
        play_state.hotbar.on_inventory_changed(&play_state.inventory);
        play_state.show_toast(text);
    }
}

/// Uses the Claim Flag: claims the building the player stands in, or releases it.
/// Only a cleared building can be claimed (no zombie within the claim radius).
fn place_claim_flag(play: &mut PlaySide, actors: &mut ActorsState, world: &WorldState) {
    let (Some(play_state), Some(p), Some(wg)) = (
        play.play.as_mut(),
        actors.player_ctrl.as_ref(),
        world.world_gen.as_deref(),
    ) else {
        return;
    };
    if !play_state.inventory.has("claim_flag", 1) {
        return;
    }
    let at = p.position;
    let radius = play_state.claims.config().map_or(25.0, |c| c.claim_radius_m);
    let near = actors.zombies.as_ref().map_or(0, |z| {
        game::claims::zombies_within(z.active().iter().map(|a| a.position), at, radius)
    });
    let indoors = wg.indoors(at.x, at.z);
    let text = play_state.claims.try_claim(at, indoors, near);
    play_state.show_toast(text);
}

/// Heals (positive amount) or applies sickness damage from spoiled food.
fn apply_health(amount: f32, actors: &mut ActorsState) {
    if let Some(c) = actors.combat.as_mut() {
        if amount > 0.0 {
            c.health.heal(amount);
        } else {
            // Spoiled food: sickness damage (no flinch)
            let now = actors.downed.last_play_time();
            c.take_damage_with_downed(
                &[-amount],
                &mut actors.downed.machine,
                now,
                false,
            );
        }
    }
}
