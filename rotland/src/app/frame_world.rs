//! Survival needs, gun shooting, world entity interactions, and camp life updates.

use engine::Input;
use glam::Vec3;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

use super::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};
use crate::{camp_ui, hub_ui, shooting, trunk_play, wildlife};

/// Ticks survival needs (hunger, thirst) and active crafting timers.
pub fn update_needs(
    dt: f32,
    play: &mut PlaySide,
    actors: &mut ActorsState,
    audio: &mut Option<audio::Audio>,
) {
    let _phase = engine::timing::PhaseScope::new("world streaming");
    if let (Some(play_state), Some(p), Some(c)) = (
        play.play.as_mut(),
        actors.player_ctrl.as_mut(),
        actors.combat.as_mut(),
    ) {
        let dead = c.is_dead() || actors.downed.is_down();
        let (damage, heal) = play_state.needs_tick(
            dt,
            p.is_sprinting,
            dead,
            (c.health.current(), c.health.max()),
            &mut p.stamina,
        );
        if heal > 0.0 {
            c.health.heal(heal);
        }
        let boost_heal = play_state.boosts.update(dt);
        if boost_heal > 0.0 && !dead {
            c.health.heal(boost_heal);
        }
        let nvg_cfg = play_state.boosts_cfg.night_vision;
        play_state.night_vision.update(dt, &mut play_state.inventory, &nvg_cfg);
        if play_state.surgery.tick(dt)
            && !dead
            && play_state.inventory.remove("surgery_kit", 1)
        {
            c.health.heal(c.health.max());
            play_state.hotbar.on_inventory_changed(&play_state.inventory);
            play_state.show_toast("Surgery complete: full health".into());
        }
        if damage > 0.0 {
            let now = actors.downed.last_play_time();
            let ev = c.take_damage_with_downed(
                &[damage],
                &mut actors.downed.machine,
                now,
                false,
            );
            if ev.downed_now {
                log::info!("the player was downed by hunger or thirst");
            }
            if ev.died {
                if let Some(pv) = actors.player_visual.as_mut() {
                    pv.animator.play_die();
                }
                log::info!("the player died of hunger or thirst");
            }
        }
        play_state.health_full = c.health.current() >= c.health.max();
        if let Some(toast) = play_state.camp.craft_tick(dt, &mut play_state.inventory, dead) {
            if let Some(a) = audio.as_mut() {
                a.event("craftDone", None);
            }
            play_state.hotbar.on_inventory_changed(&play_state.inventory);
            play_state.show_toast(toast);
        }
    }
}

/// Guns shooting, reload, bash, and world interaction prompts (crates, NPCs, cars, butchering).
pub fn update_world_interactions(
    input: &Input,
    dt: f32,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
    audio: &mut Option<audio::Audio>,
) {
    let _phase = engine::timing::PhaseScope::new("world streaming");
    if let Some(st) = world.streamer.as_ref() {
        let current = st.chunks.len();
        if current > world.last_chunk_count {
            for _ in 0..(current - world.last_chunk_count) {
                engine::timing::count_new_chunk();
            }
        }
        world.last_chunk_count = current;
    }
    let alive_now = !actors.combat.as_ref().is_some_and(|c| c.is_dead()) && !actors.downed.is_down();
    if let (Some(play_state), Some(p)) = (play.play.as_mut(), actors.player_ctrl.as_mut())
        && alive_now
        && session.scene == "play"
    {
        let captured = ui.cursor_captured;
        let in_car = actors.cars.as_ref().is_some_and(|c| c.driven_car_id.is_some());
        let shoot = shooting::ShootInput {
            // --autoattack clicks every other frame, so semi-automatic guns see a fresh press each time
            fire_pressed: (session.autoattack && ((session.time * 10.0) as u32).is_multiple_of(2))
                || (captured && input.mouse_pressed(MouseButton::Left)),
            fire_held: captured && input.mouse_held(MouseButton::Left),
            // R reloads on foot, flip recovery in a car
            reload_pressed: !in_car && input.pressed(ui.keys.reload),
            aiming: captured && input.mouse_held(MouseButton::Right),
        };
        render.gun_feel.update(dt);
        let animal_bonus = play_state.camp.skills.get_bonus("animalDamage");
        if let Some(z) = actors.zombies.as_mut()
            && let Some(ev) = play_state.shoot_tick(
                dt,
                shoot,
                render.camera.position,
                render.camera.forward(),
                &mut wildlife::Prey {
                    zombies: z,
                    animals: actors.wildlife.as_mut().map(|w| &mut w.sim),
                    animal_bonus,
                },
                &world.physics,
            )
            && let Some(c) = actors.combat.as_mut()
        {
            c.kills += ev.kills;
            c.shots += ev.shots_fired;
            if let Some(pv) = actors.player_visual.as_mut() {
                for _ in 0..ev.shots_fired { pv.animator.on_gun_fired(); }
                if ev.reload_started
                    && let Some(gun) = play_state.gun.as_ref()
                {
                    pv.animator.on_reload_started(gun.reload_time);
                }
            }
            if ev.shots_fired > 0 {
                actors.fp_sway.trigger_shot();
            }
            let active_id = play_state.gun.as_ref().map(|g| g.id.as_str());
            let kick_mult = active_id.map_or(1.0, |id| {
                game::kick_mult(play_state.equipped_mods(), id, &play_state.attachments)
            });
            render.gun_feel.set_kick_mult(kick_mult);
            render.gun_feel.set_context(active_id, shoot.aiming);
            if let Some(weapon_id) = ev.fired_weapon.as_deref() {
                let fp = actors.camera_rig.as_ref().is_some_and(|r| r.is_first_person);
                let dir = render.camera.forward();
                let muzzle_pos = if fp {
                    let right = dir.cross(glam::Vec3::Y).normalize_or_zero();
                    let up = right.cross(dir).normalize_or_zero();
                    render.camera.position + right * 0.25 - up * 0.14 + dir * 0.72
                } else {
                    p.position + glam::Vec3::Y * 1.35 + dir * 0.7
                };
                render.gun_feel.set_muzzle(muzzle_pos, dir);
                for _ in 0..ev.shots_fired {
                    render.gun_feel.on_shot(weapon_id);
                }
            }
            // No bullets in the gun or the bag: the click swings it as a club (Godot GunBash)
            if ev.bash
                && let Some(gun) = play_state.gun.as_ref()
            {
                c.bash(gun, &mut p.stamina);
            }
            if let Some(a) = audio.as_mut() {
                let at = render.camera.position;
                if ev.shots_fired > 0
                    && let Some(sound) = play_state
                        .gun
                        .as_ref()
                        .and_then(|g| a.data.weapon_sound(&g.id, "shot"))
                        .map(str::to_string)
                {
                    a.play_at(&sound, at);
                }
                if ev.reload_started {
                    a.event("reload", Some(at));
                }
                if ev.empty_click || ev.jammed || (ev.broken && shoot.fire_pressed) {
                    a.event("dryFire", Some(at));
                }
            }
            c.noises.extend(ev.noise);
        }
        actors.fp_sway.fp_kick = render.gun_feel.fp_kick();
        if let Some(rig) = actors.camera_rig.as_mut() {
            let (pitch_deg, yaw_deg) = render.gun_feel.view_kick_deg();
            rig.kick_pitch_deg = pitch_deg;
            rig.kick_yaw_deg = yaw_deg;
        }

        // Crates within reach: only the nearby chunks' spots are looked at
        let facing = game::yaw_forward(p.yaw);
        world.near_crates_scratch.clear();
        if let Some(st) = world.streamer.as_ref() {
            for c in st.chunks.values() {
                for spot in &c.crates {
                    if spot.position.distance_squared(p.position) < 25.0 {
                        world.near_crates_scratch.push(spot.clone());
                    }
                }
            }
        }
        world
            .near_crates_scratch
            .retain(|s| play.metro_radio.can_open_crate(&s.crate_id));
        // E talks to the camp person in front (trader, banker, bounty board) before crates and items
        let npc = actors
            .camp_npcs
            .as_ref()
            .and_then(|c| c.facing(p.position, facing));
        let interact_range = play_state.camp.gunsmith_config.interact_range;
        let shopkeeper = actors
            .gunsmith_world
            .facing_shopkeeper(p.position, facing, interact_range)
            .map(|(k, d)| (k.town_key.clone(), k.position, d));
        // --hold-e (dev) is one press per run, like a real key press (R44 fix)
        let hold_press = session.test_flags.hold_e
            && !play.safe_house.test_press_spent
            && session.play_time >= crate::safe_house_play::TEST_ACTION_DELAY_S;
        if hold_press {
            play.safe_house.test_press_spent = true;
        }
        let pressed = (input.pressed(ui.keys.interact) || hold_press)
            && !ui.screen_open()
            && !ui.e_used;
        play_state.camp.player_at = p.position;

        // A car within reach: E drives it; with a fuel can, F pours it in (Godot CarDriver / CarFuel)
        let mut car_prompt = None;
        let mut car_dist = f32::INFINITY;
        // The back of a parked car: E opens its trunk (Godot PlayerInteractor / TrunkScreen)
        if npc.is_none()
            && shopkeeper.is_none()
            && let Some(cars) = actors.cars.as_ref()
            && cars.driven_car_id.is_none()
            && let Some(id) = trunk_play::trunk_in_front(cars, p.position, facing, render.car_markers.trunk)
        {
            car_prompt = Some(trunk_play::OPEN_TRUNK_PROMPT.to_string());
            car_dist = 2.5;
            if pressed {
                actors.open_trunk = Some(id);
                ui.hub = Some(hub_ui::HubUiState::new(hub_ui::HubScreen::Trunk));
                if let Some(a) = audio.as_mut() {
                    a.play_at("car_door", p.position);
                }
            }
        }
        if let (None, None, Some(cars)) = (&npc, &car_prompt, actors.cars.as_mut())
            && cars.driven_car_id.is_none()
            // Parked-car interaction matches drivable and wrecked cars (repairs can revive a wreck)
            && let Some(car) = cars
                .live_cars()
                .filter(|c| c.body.position.distance(p.position) < 3.5)
                .min_by(|a, b| {
                    a.body
                        .position
                        .distance(p.position)
                        .total_cmp(&b.body.position.distance(p.position))
                })
        {
            let id = car.id.clone();
            car_dist = car.body.position.distance(p.position);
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
            if pressed && can_drive && cars.try_enter(p.position, facing).is_some() {
                actors.car_camera.activate();
                if let Some(a) = audio.as_mut() {
                    a.play_at("car_door", p.position);
                }
                play_state.show_toast(
                    "W/S drive, A/D steer, Space handbrake, L lights, H horn, V camera, E exit".into(),
                );
                car_prompt = None;
                car_dist = f32::INFINITY;
            }
        }
        let npc = if car_prompt.is_some() { None } else { npc };

        // A corpse in front (or one being butchered) comes next: E starts the butchering timer
        let mut corpse_prompt = None;
        let mut corpse_dist = f32::INFINITY;
        if let (None, Some(w)) = (&npc, actors.wildlife.as_mut()) {
            let (prompt, toast) = w.butcher_tick(
                dt,
                pressed,
                p.position,
                facing,
                &mut play_state.inventory,
                &mut play_state.camp.skills,
            );
            if let Some(t) = toast {
                play_state.show_toast(t);
                play_state.hotbar.on_inventory_changed(&play_state.inventory);
            }
            if prompt.is_some() {
                corpse_dist = 2.0;
            }
            corpse_prompt = prompt;
        }

        // A campfire in front: E cooks (opens the bag's crafting) or relights it with wood
        let mut fire_prompt = None;
        let mut fire_dist = f32::INFINITY;
        let mut open_crafting = false;
        if npc.is_none() && corpse_prompt.is_none() {
            let fires = play_state.camp.campfires.campfires_mut();
            if let Some(fire) = fires
                .iter_mut()
                .filter(|f| f.distance_flat(p.position) < 2.0)
                .min_by(|a, b| {
                    a.distance_flat(p.position)
                        .total_cmp(&b.distance_flat(p.position))
                })
            {
                fire_dist = fire.distance_flat(p.position);
                fire_prompt = Some(fire.prompt(Some(&play_state.inventory)).to_string());
                if pressed {
                    match fire.interact(&mut play_state.inventory) {
                        game::CampfireInteractResult::OpenCrafting => open_crafting = true,
                        game::CampfireInteractResult::Relit => {
                            play_state.show_toast("The fire is burning again".into());
                            play_state.hotbar.on_inventory_changed(&play_state.inventory);
                        }
                        game::CampfireInteractResult::NeedsWood => {
                            play_state.show_toast("Needs wood".into())
                        }
                    }
                }
            }
        }
        if open_crafting {
            let mut hub = hub_ui::HubUiState::new(hub_ui::HubScreen::Tab(hub_ui::HubTab::Bag));
            hub.set_status("Cooking at the campfire");
            ui.hub = Some(hub);
        }
        let mut other_dist = corpse_dist.min(fire_dist).min(car_dist);
        let corpse_prompt = corpse_prompt.or(fire_prompt).or(car_prompt);
        let free = npc.is_none() && corpse_prompt.is_none();

        let rescue_interact = if free
            && let (Some(rescue), Some(z)) = (play.rescue.as_mut(), actors.zombies.as_ref())
        {
            crate::rescue_play::interact_tick(rescue, p.position, z, play_state, play.companions.as_mut(), pressed)
        } else {
            None
        };
        if rescue_interact.as_ref().is_some_and(|r| r.consumed_press) {
            ui.e_used = true;
        }
        let free_world = free && rescue_interact.is_none();
        let console_pos = world
            .world_gen
            .as_deref()
            .and_then(|wg| metro_radio_console_pos(wg, p.position));
        let radio_interact = if free_world {
            play.metro_radio
                .interact_tick(dt, p.position, console_pos, play_state, pressed)
        } else {
            play.metro_radio.advance_playback(dt, play_state);
            None
        };
        if radio_interact.as_ref().is_some_and(|r| r.consumed_press) {
            ui.e_used = true;
        }
        let free_world = free_world && radio_interact.is_none();

        // R44-05 safe house: claim, bed, storage, rope ladder, fast travel signs
        let home_sign = world.world_gen.as_deref().and_then(|wg| wg.home_sign_pos());
        let at = p.position;
        let chase_r = play.safe_house.chase_radius_m();
        let zombies = actors.zombies.as_ref();
        let chasing = || {
            zombies.map_or(0, |z| {
                game::chasing::count_chasing_near(z.active().iter().map(|a| (a.position, a.is_chasing)), at, chase_r)
            })
        };
        let safe_interact = if let Some(test) =
            play.safe_house.test_travel(session.test_flags.travel.as_deref(), session.play_time, home_sign, &chasing)
        {
            Some(test)
        } else if free_world {
            play.safe_house.interact_tick(at, pressed, home_sign, &chasing)
        } else {
            None
        };
        if safe_interact.as_ref().is_some_and(|r| r.consumed_press) {
            ui.e_used = true;
        }
        if let Some(effect) = safe_interact.as_ref().and_then(|r| r.effect) {
            use crate::safe_house_play::SafeHouseEffect;
            match effect {
                SafeHouseEffect::Rested { hour } => {
                    play.clock.set_time(hour);
                    play.hour = play.clock.hour;
                }
                SafeHouseEffect::OpenBank => {
                    ui.camp_ui = Some(camp_ui::CampUiState::new(camp_ui::CampScreen::Bank));
                }
                SafeHouseEffect::Travel { hours, .. } => {
                    let _ = play.clock.advance_hours(hours);
                    play.hour = play.clock.hour;
                }
                SafeHouseEffect::Claimed | SafeHouseEffect::ToggleLadder { .. } | SafeHouseEffect::TravelBlocked => {}
            }
            if let Some(text) = play.safe_house.toast(effect) {
                play_state.show_toast(text);
            }
        }
        if let Some(r) = &safe_interact
            && r.prompt.is_some()
        {
            other_dist = other_dist.min(r.distance);
        }
        let free_world = free_world && safe_interact.is_none();

        // The rooftop trader (R44-05): E opens the rooftop shop with its own stock
        let roof_trader = if free_world && npc.is_none() {
            world
                .world_gen
                .as_deref()
                .and_then(|wg| crate::rooftop_npcs::trader_position(wg, p.position))
                .filter(|tp| tp.distance(p.position) <= interact_range)
        } else {
            None
        };
        if let Some(tp) = roof_trader {
            play_state.set_prompt("[E] Rooftop trader".into());
            other_dist = other_dist.min(tp.distance(p.position));
            if pressed {
                play.safe_house.shop_on_roof = true;
                ui.camp_ui = Some(camp_ui::CampUiState::new(camp_ui::CampScreen::Shop));
            }
        }

        // A bed in front comes before crates; tilling with a hoe only when nothing else is offered
        let bed = free_world && play_state.camp.bed_in_front(p.position, facing).is_some();
        play_state.interact_tick(dt, pressed && free_world && !bed, p.position, facing, &world.near_crates_scratch);
        // The safe house prompt (R44 fix) goes after the crate prompt, which overwrites the prompt each frame
        if let Some(r) = &safe_interact
            && let Some(text) = &r.prompt
        {
            play_state.set_prompt(text.clone());
        }
        if play_state.has_prompt()
            && let Some(target) = crate::crates::find_target(p.position, facing, &world.near_crates_scratch, &play_state.world_items)
        {
            let d = match target {
                crate::crates::InteractTarget::Crate(s) => s.position.distance(p.position),
                crate::crates::InteractTarget::WorldItem(_, w) => w.position.distance(p.position),
            };
            other_dist = other_dist.min(d);
        }
        if free_world && (bed || !play_state.has_prompt()) {
            let physics = &world.physics;
            let ground = |spot: Vec3| {
                physics
                    .raycast(spot + Vec3::Y * 3.0, Vec3::NEG_Y, 6.0)
                    .map(|h| (h.point, h.normal))
            };
            let farm_press = pressed && !play_state.picked_up;
            if let Some((prompt, toast)) = play_state.camp.farm_interact(
                p.position,
                facing,
                &mut play_state.inventory,
                farm_press,
                ground,
            ) {
                if !prompt.is_empty() {
                    play_state.set_prompt(prompt);
                    other_dist = other_dist.min(2.0);
                }
                if let Some(t) = toast {
                    play_state.show_toast(t);
                    play_state.hotbar.on_inventory_changed(&play_state.inventory);
                }
            }
        }
        if let Some(text) = corpse_prompt {
            play_state.set_prompt(text);
        }
        if let Some(r) = &rescue_interact {
            if let Some(text) = &r.prompt {
                play_state.set_prompt(text.clone());
            }
            other_dist = other_dist.min(r.distance);
        }
        if let Some(r) = &radio_interact {
            if let Some(text) = &r.prompt {
                play_state.set_prompt(text.clone());
            }
            other_dist = other_dist.min(r.distance);
        }
        if let (true, Some(a)) = (play_state.picked_up, audio.as_mut()) {
            a.event("pickup", None);
        }

        // E on the player's own dog opens its menu (Godot DogMenu)
        if let (None, Some(d)) = (&npc, actors.dogs.as_ref())
            && rescue_interact.is_none()
            && let Some((_, name)) = d.own_dog_in_front(p.position, facing)
        {
            play_state.set_prompt(format!("[E] {name}"));
            other_dist = other_dist.min(2.0);
            if pressed {
                ui.hub = Some(hub_ui::HubUiState::new(hub_ui::HubScreen::DogMenu));
            }
        }
        if let (Some((_, role, _)), Some(d)) = (&npc, actors.dogs.as_mut())
            && role == "breeder"
        {
            // The breeder sells puppies (Godot DogBreeder)
            let price = d.sim.config.price;
            play_state.set_prompt(if d.sim.has_dog() {
                "[E] Dog breeder (you already have a dog)".into()
            } else {
                format!("[E] Buy a puppy (${price})")
            });
            other_dist = other_dist.min(2.0);
            if pressed {
                let now = (play.clock.day as f64 - 1.0) * 24.0 + play.clock.hour as f64;
                let text = match d.sim.buy_from_breeder(
                    &mut play_state.camp.wallet,
                    p.position + facing * 1.5,
                    play.clock.day,
                    now,
                ) {
                    Ok(_) => "You bought a puppy. Press E on it for its menu, G to make it stay"
                        .to_string(),
                    Err(e) => e,
                };
                play_state.show_toast(text);
            }
        } else if let Some((id, role, mut prompt)) = npc {
            if role == "gunsmith" {
                play_state.set_prompt(prompt);
                let npc_d = actors
                    .camp_npcs
                    .as_ref()
                    .and_then(|c| {
                        c.director
                            .fixed_npcs()
                            .iter()
                            .find(|n| n.id == id)
                            .map(|n| n.position.distance(p.position))
                    })
                    .unwrap_or(2.5);
                other_dist = other_dist.min(npc_d);
                if pressed {
                    let tier = play_state.camp.upgrades.level(game::UpgradeLine::Gunsmith);
                    let anchor = actors.camp_npcs.as_ref().and_then(|c| {
                        c.director
                            .fixed_npcs()
                            .iter()
                            .find(|n| n.id == id)
                            .map(|n| n.position)
                    });
                    ui.gunsmith = Some(crate::gunsmith_play::GunsmithSession::new(
                        rotland_ui::gunsmith_ui::GunsmithTab::Buy,
                        game::ShopKind::Camp { tier },
                        anchor,
                    ));
                    ui.cursor_captured = false;
                }
            } else {
                let mut screen = match role.as_str() {
                    "trader" => Some(camp_ui::CampScreen::Shop),
                    "banker" => Some(camp_ui::CampScreen::Bank),
                    r if r.starts_with("bounty") => Some(camp_ui::CampScreen::Bounties),
                    "board" | "camp_board" | "upgrades" => Some(camp_ui::CampScreen::Upgrades),
                    "guild" => Some(camp_ui::CampScreen::Guild),
                    _ => None,
                };
                if role == "trader" {
                    prompt = "[E] Trader   [B] Camp Board".to_string();
                    if input.pressed(winit::keyboard::KeyCode::KeyB) && !ui.screen_open() {
                        screen = Some(camp_ui::CampScreen::Upgrades);
                        ui.camp_ui = Some(camp_ui::CampUiState::new(camp_ui::CampScreen::Upgrades));
                    }
                }
                play_state.set_prompt(prompt);
                let npc_d = actors.camp_npcs.as_ref().and_then(|c| {
                    c.director.fixed_npcs().iter().find(|n| n.id == id).map(|n| n.position.distance(p.position))
                        .or_else(|| c.director.residents().iter().find(|r| r.id == id).map(|r| r.position.distance(p.position)))
                }).unwrap_or(2.5);
                other_dist = other_dist.min(npc_d);
                if let (true, Some(s)) = (pressed, screen) {
                    ui.camp_ui = Some(camp_ui::CampUiState::new(s));
                    play.safe_house.shop_on_roof = false; // the camp's own trader (R44-05)
                }
            }
        } else if let Some((town_key, keeper_pos, keeper_dist)) = shopkeeper {
            let shop_name = play_state
                .camp
                .gunsmith_config
                .towns
                .get(&town_key)
                .map_or("Gun Shop", |t| t.name.as_str());
            play_state.set_prompt(format!("[E] {shop_name}"));
            other_dist = other_dist.min(keeper_dist);
            if pressed {
                ui.gunsmith = Some(crate::gunsmith_play::GunsmithSession::new(
                    rotland_ui::gunsmith_ui::GunsmithTab::Buy,
                    game::ShopKind::Town { key: town_key },
                    Some(keeper_pos),
                ));
                ui.cursor_captured = false;
            }
        }

        // Ladder prompt: show when in reach of a rail, choosing the nearest interactable
        let empty_rails = [];
        let rails = world
            .streamer
            .as_ref()
            .map(|s| s.ladders.as_slice())
            .unwrap_or(&empty_rails);
        if let Some((ladder_end, ladder_dist)) =
            game::nearest_ladder_end(p.position, rails, actors.climb.is_active())
            && ladder_dist < other_dist
        {
            play_state.set_prompt(ladder_end.prompt().to_string());
        }
    }

    // Zombies chase the living player; while dead they lose the target
    if let (Some(play_state), Some(z), Some(w), Some(p)) = (
        play.play.as_mut(),
        actors.zombies.as_mut(),
        world.world_gen.as_ref(),
        actors.player_ctrl.as_ref(),
    ) {
        let forward = game::yaw_forward(p.yaw);
        let night = !(6.0..20.0).contains(&play.hour);
        play_state.spawn_tick(dt, actors.player, forward, night, z, &world.physics, w);
        play_state.metro_herds.tick(
            session.play_time,
            play.clock.day,
            actors.player,
            play_state.spawner_hard_cap(),
            z,
            &world.physics,
            w,
            session.seed as u64,
        );
        play_state.stadium_horde.tick(
            play.hour,
            actors.player,
            play_state.spawner_hard_cap(),
            z,
            &world.physics,
            w,
        ); // R45-05
    }
    if !play.clock_frozen {
        let before = play.clock.day as f32 * 24.0 + play.clock.hour;
        play.clock.advance(dt);
        play.hour = play.clock.hour;
        // Fires burn in game hours (Godot Campfire: 5 h per load of wood)
        let hours = play.clock.day as f32 * 24.0 + play.clock.hour - before;
        play.elapsed_hours = hours.max(0.0);
        if let Some(play_state) = play.play.as_mut() {
            play_state.camp.campfires.advance_hours(hours.max(0.0));
        }
    } else {
        play.elapsed_hours = 0.0;
    }
    if let Some(play_state) = play.play.as_mut() {
        for f in play_state.camp.campfires.campfires_mut() {
            f.visuals.update(dt);
        }
    }
    if let Some(c) = actors.camp_npcs.as_mut() {
        let alive = !actors.combat.as_ref().is_some_and(|cb| cb.is_dead());
        let player = alive.then_some(actors.player);
        c.update(dt, play.hour, player);
    }
    if let Some(rv) = actors.rescue_view.as_mut() {
        rv.update(dt);
    }
    actors.gunsmith_world.update(dt);
}

fn metro_radio_console_pos(world_gen: &world::WorldGenerator, player_pos: Vec3) -> Option<Vec3> {
    let metro = world_gen.metro_world()?;
    let plan = world::metro::climb_towers(metro)
        .into_iter()
        .find(|p| p.kind == world::metro::ClimbKind::Landmark)?;
    let t = metro.towers.get(plan.tower)?;
    if (player_pos.x - t.pos.x).abs() > 40.0 || (player_pos.z - t.pos.y).abs() > 40.0 {
        return None;
    }
    let chunk = (
        (t.pos.x / world::WorldGenerator::CHUNK_SIZE).floor() as i32,
        (t.pos.y / world::WorldGenerator::CHUNK_SIZE).floor() as i32,
    );
    world::metro::climb_in_chunk(metro, chunk, &|x, z| world_gen.height(x, z))
        .props
        .into_iter()
        .find(|p| p.model == "radio_console")
        .map(|p| p.position)
}
