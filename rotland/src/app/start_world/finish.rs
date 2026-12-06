use super::*;

/// Starts the ground fire, weather, sky, warmth and the first camera.
pub(super) fn finish_world(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    session: &SessionState,
    camp: &world::SettlementSite,
) {
    // R89: a scene can start a grass fire (or a molotov burst) next to the player
    if let (Some(f), Some(wg)) = (session.test_flags.fire.clone(), world.world_gen.as_deref()) {
        let at = actors.player + glam::Vec3::new(f.offset[0], 0.0, f.offset[1]);
        if f.molotov {
            render.wet.fire.ignite_molotov(at, wg);
        } else {
            render.wet.fire.ignite(at, f.radius_m, 0.0, wg);
        }
    }
    // R32-03: weather (fog, sky tint, particles, zombie senses) and R32-05: body warmth.
    match world::weather::WeatherData::load() {
        Ok(weather_data) => {
            let mut weather = crate::weather_play::WeatherPlay::new(gpu, session.seed, weather_data);
            if let Some(file) = session.loaded_save.as_ref() {
                weather.apply_save(file.systems.world.as_ref().and_then(|w| w.weather.as_ref()));
            }
            // R88: a scene can start the ground wet or dry
            if let Some(wet) = session.test_flags.wetness {
                weather.set_wetness(wet);
            }
            play.weather = Some(weather);
        }
        Err(e) => log::error!("weather data: {e}"),
    }
    match crate::sky_play::SkyData::load() {
        Ok(sky_data) => play.sky = Some(crate::sky_play::SkyPlay::new(gpu, sky_data)),
        Err(e) => log::error!("sky data: {e}"),
    }
    match game::survival::temperature::TemperatureData::load(&paths::repo_path("data/temperature.json")) {
        Ok(temp_data) => {
            match crate::temperature_play::TemperaturePlay::new(temp_data, &paths::repo_path("data/items.json")) {
                Ok(mut temp) => {
                    if let Some(file) = session.loaded_save.as_ref() {
                        temp.apply_save(file.systems.world.as_ref().and_then(|w| w.body_temp));
                    }
                    play.temperature = Some(temp);
                }
                Err(e) => log::error!("warmth: {e}"),
            }
        }
        Err(e) => log::error!("temperature data: {e}"),
    }
    if session.scene == "play" && !session.free_cam {
        if let (Some(rig), Some(p)) = (actors.camera_rig.as_ref(), actors.player_ctrl.as_ref()) {
            render.camera = rig.camera(&p.position, &world.physics);
        }
    } else if session.walk {
        camera_follow(&mut render.camera, actors.player, 0.0);
    } else {
        render.camera.position = actors.player + Vec3::new(0.0, 1.6, 0.0);
        render.camera.look_at(camp.center + Vec3::new(0.0, 1.2, 0.0));
    }
}
