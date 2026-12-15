//! Per-frame weather and body warmth ticks (R32-03, R32-05).

use glam::Vec3;

use super::state::{ActorsState, PlaySide, WorldState};
use crate::temperature_play::TemperatureTickInput;

/// Advances weather, then body warmth; applies cold/heat damage through the normal damage path.
pub fn update_weather_and_warmth(dt: f32, play: &mut PlaySide, world: &WorldState, actors: &mut ActorsState) {
    let Some(generator) = world.world_gen.as_deref() else {
        return;
    };
    let player = actors.player;
    let dt_game = if play.clock_frozen { 0.0 } else { dt };
    // V10 W1: the season follows the clock (day + hour) and drives warmth, weather, snow and crops.
    let (day, hour_now) = (play.clock.day, play.hour);
    play.seasons.update(day, hour_now);
    let season_temp_offset = play.seasons.temp_offset_c();
    let season_weather = play.seasons.weather_weights();
    // R88: game day with the hour as a fraction (day 1 at 00:00 is 0.0) for the storm fronts
    let day_f = (play.clock.day - 1) as f32 + play.hour / 24.0;
    let hour = play.hour;
    if let Some(weather) = play.weather.as_mut() {
        weather.tick(dt_game, player, generator, day_f, hour, season_weather);
        // V10 W6 W5: while acid rain runs the sky rains.
        let acid = play
            .play
            .as_ref()
            .is_some_and(|p| p.world_events.effects().acid_damage_per_second > 0.0);
        if acid {
            weather.state.kind = world::weather::WeatherKind::Rain;
            weather.state.intensity = weather.state.intensity.max(0.35);
        }
        play.blizzard
            .update(weather.state.kind, weather.state.intensity, play.seasons.season());
    } else {
        play.blizzard.clear();
    }
    let blizzard_strength = play.blizzard.strength();
    if let Some(sky) = play.sky.as_mut() {
        sky.tick(dt_game, play.weather.as_ref().map(|w| &w.state));
    }
    let (Some(temp), Some(weather), Some(pl)) = (
        play.temperature.as_mut(),
        play.weather.as_ref(),
        play.play.as_mut(),
    ) else {
        return;
    };
    if std::mem::take(&mut pl.hand_warmer_pending) {
        temp.activate_hand_warmer(&mut pl.inventory);
    }
    let sample = generator.biome_sample(player.x, player.z);
    let lit: Vec<Vec3> = pl
        .camp
        .campfires
        .campfires()
        .iter()
        .filter(|c| c.permanent || c.remaining_hours > 0.0)
        .map(|c| c.position)
        .collect();
    // V10 S2: the worn clothing soaks in the rain or while swimming and dries fast near a fire.
    let near_fire = lit.iter().any(|fire| {
        fire.distance_squared(player)
            <= crate::temperature_play::CAMPFIRE_WARMTH_RADIUS_M
                * crate::temperature_play::CAMPFIRE_WARMTH_RADIUS_M
    });
    let swimming = actors
        .player_ctrl
        .as_ref()
        .is_some_and(|ctrl| ctrl.in_deep_water);
    let rain = if weather.raining() {
        weather.state.intensity.max(0.2)
    } else {
        0.0
    };
    pl.clothing
        .step_wetness(&pl.clothing_cfg, dt_game, rain, swimming, near_fire);
    // V10 W6 W5: acid rain burns the player outside without a roof or a hood.
    let acid = pl.world_events.effects().acid_damage_per_second;
    let hooded = pl.clothing.worn(game::clothing::ClothingSlot::Head).is_some()
        || pl.clothing.worn(game::clothing::ClothingSlot::Face).is_some();
    if acid > 0.0
        && rain > 0.0
        && !hooded
        && !generator.indoors(player.x, player.z)
        && let Some(c) = actors.combat.as_mut()
    {
        let now = actors.downed.last_play_time();
        c.take_damage_with_downed(&[acid * dt_game], &mut actors.downed.machine, now, false);
    }
    // V10 W5 S6: the mask filter drains while worn, and the badlands air hurts without a working mask.
    let hygiene = pl
        .hygiene
        .tick(dt_game, sample.primary == world::BiomeId::Badlands, &pl.hygiene_cfg);
    if hygiene.toxic_damage > 0.0
        && let Some(c) = actors.combat.as_mut()
    {
        let now = actors.downed.last_play_time();
        c.take_damage_with_downed(&[hygiene.toxic_damage], &mut actors.downed.machine, now, false);
    }
    // V10 S3: a warm meal adds insulation for a while.
    let clothing_insulation = pl.clothing.warmth_insulation(&pl.clothing_cfg) + pl.nutrition.warmth_bonus();
    let in_camp = generator
        .settlements()
        .iter()
        .any(|s| s.contains(player, 0.0, generator.config()));
    let res = temp.tick(
        &TemperatureTickInput {
            dt: dt_game,
            player_pos: player,
            hour: play.hour,
            biome_registry: generator.biome_registry(),
            biome_sample: &sample,
            weather: &weather.state,
            lit_campfires: &lit,
            in_camp,
            indoors: generator.indoors(player.x, player.z),
            inventory: &pl.inventory,
            clothing_insulation,
            season_temp_offset_c: season_temp_offset,
            blizzard_strength,
        },
        Some(&mut pl.thirst),
    );
    if let Some(p) = actors.player_ctrl.as_mut() {
        p.stamina.warmth_regen_multiplier = res.stamina_regen_mult;
    }
    temp.hud_tier = sample.tier;
    use game::survival::temperature::TempState;
    play.hint_ctx.temp_cold = matches!(res.state, TempState::Freezing | TempState::Cold);
    play.hint_ctx.temp_hot = matches!(res.state, TempState::Hot | TempState::Overheated);
    if res.health_damage > 0.0
        && let Some(c) = actors.combat.as_mut()
    {
        let now = actors.downed.last_play_time();
        c.take_damage_with_downed(&[res.health_damage], &mut actors.downed.machine, now, false);
    }
}
