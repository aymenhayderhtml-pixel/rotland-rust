use super::*;

/// Places the camp's car, beds, fire and the test-scene animals and dog, and the rescue state.
pub(super) fn camp_setup(
    gpu: &Gpu,
    render: &mut RenderState,
    play: &mut PlaySide,
    actors: &mut ActorsState,
    session: &mut SessionState,
    world_gen: &WorldGenerator,
    save_file: &Option<save::SaveFile>,
) {
    // The camp's parked car outside the gate, half a tank (Godot CarManager.EnsureCampCar)
    if let (Some(cars), Some(site)) = (actors.cars.as_mut(), world_gen.settlements().first())
        && !cars.has_record(game::CAMP_CAR_ID)
    {
        let local = site.center + site.local(7.0, 0.0, -27.0);
        let at = Vec3::new(local.x, world_gen.height(local.x, local.z) + 1.0, local.z);
        let cfg = cars.config.clone();
        cars.spawn_car(
            game::CAMP_CAR_ID,
            &cfg.camp_colour,
            at,
            site.yaw,
            cfg.camp_fuel_frac * cfg.tank_litres,
            cfg.health,
        );
    }
    if render.campfire_meshes.is_none() {
        render.campfire_meshes = Some(campfire_mesh::CampfireMeshes::new(&gpu.device));
    }
    // The camp's four beds (a loaded save may already have them) and its fire (the model's marker)
    if let Some(play_state) = play.play.as_mut() {
        if let (Some(pack), Some(site)) = (render.pack.as_ref(), world_gen.settlements().first())
            && let Some(m) = pack.find("settlement")
            && let Some(fire) = game::settlement_campfire_from_markers(
                &m.markers,
                Mat4::from_translation(site.center) * Mat4::from_rotation_y(site.yaw),
            )
        {
            play_state.camp.campfires.add(fire);
        }
        play_state.camp.farm.ensure_camp_plots(world_gen.settlements());
        for (id, n) in &session.give {
            play_state.inventory.add(id, *n);
        }
        play_state.hotbar.on_inventory_changed(&play_state.inventory);
    }
    if let (Some(yaw), Some(p), Some(rig)) = (
        session.start_yaw,
        actors.player_ctrl.as_mut(),
        actors.camera_rig.as_mut(),
    ) {
        p.yaw = yaw;
        rig.yaw = yaw;
    }
    // --animals=...,campfire also lays a burning fire 4 m ahead (screenshots)
    if let (true, Some(play_state), Some(p)) = (
        session.near_animals.iter().any(|a| a == "campfire"),
        play.play.as_mut(),
        actors.player_ctrl.as_ref(),
    ) {
        let at = actors.player + game::yaw_forward(p.yaw) * 4.0;
        play_state.camp.campfires.add(game::Campfire::create(Vec3::new(
            at.x,
            world_gen.height(at.x, at.z),
            at.z,
        )));
    }
    session.near_animals.retain(|a| a != "campfire");
    // --campfires=N (R76, night camp scene): N lit fires spread on a ring 8-30 m around the player
    if let Some(play_state) = play.play.as_mut() {
        for k in 0..session.test_campfires {
            let angle = k as f32 * 2.399_963; // golden angle: an even spread
            let radius = 8.0 + (k as f32 * 7.3) % 22.0;
            let at = actors.player + Vec3::new(angle.cos(), 0.0, angle.sin()) * radius;
            play_state.camp.campfires.add(game::Campfire::create(Vec3::new(at.x, world_gen.height(at.x, at.z), at.z)));
        }
    }
    // ...and `dog` gives the player a grown dog beside them
    if let (true, Some(d), Some(p)) = (
        session.near_animals.iter().any(|a| a == "dog"),
        actors.dogs.as_mut(),
        actors.player_ctrl.as_ref(),
    ) {
        let at = actors.player + game::yaw_right(p.yaw) * 2.0;
        let health = d.sim.config.max_health;
        d.sim.spawn_dog(
            Vec3::new(at.x, world_gen.height(at.x, at.z), at.z),
            health,
            game::DogMode::Follow,
            "Rex",
            play.clock.day,
            game::DogGrowth::NO_START,
        );
    }
    session.near_animals.retain(|a| a != "dog");
    // ...and `drive` seats the player in the camp's car (with --autowalk it drives off)
    if let (true, Some(cars)) = (
        session.near_animals.iter().any(|a| a == "drive"),
        actors.cars.as_mut(),
    ) && let Some(car) = cars.get_mut(game::CAMP_CAR_ID)
    {
        car.set_driven(true);
        cars.driven_car_id = Some(game::CAMP_CAR_ID.to_string());
        actors.riding = game::Riding::Car(game::CAMP_CAR_ID.to_string());
    }
    session.near_animals.retain(|a| a != "drive");
    if let (Some(w), Some(p)) = (actors.wildlife.as_mut(), actors.player_ctrl.as_ref()) {
        let ahead = game::yaw_forward(p.yaw);
        let side = game::yaw_right(p.yaw);
        let n = session.near_animals.len() as f32;
        for (i, species) in session.near_animals.iter().enumerate() {
            let at = actors.player + ahead * 9.0 + side * (i as f32 - (n - 1.0) / 2.0) * 3.0;
            w.sim.spawn_at(
                species,
                Vec3::new(at.x, world_gen.height(at.x, at.z), at.z),
                None,
                None,
            );
        }
    }
    if session.scene == "play" {
        play.rescue = crate::rescue_play::load_state(world_gen, save_file.as_ref());
    }
}
