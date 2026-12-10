//! World statistics: safe house, subway, hordes, effects, breaching, and the siege split.

use engine::GameStats;

use super::super::state::{ActorsState, PlaySide, RenderState, WorldState};

/// Game hour, safe house, subway, hordes, metro density, and the visual effect counters.
pub fn world_extra_stats(
    render: &RenderState,
    world: &WorldState,
    actors: &ActorsState,
    play: &PlaySide,
) -> GameStats {
    let mut s = GameStats::new();
    // R44 safe house: game hour, claim and ladder state, rescues, zombies chasing (travel check)
    s.insert("gameHour".into(), play.hour.into());
    // R46a subway: underground (below a station's street) and the station id under the player
    s.insert("underground".into(), play.subway.underground.into());
    // MINE-3 inside mode: the mine's view this frame (inside, blocks drawn, triangles, part name)
    let mine = render.mine.as_ref().map(|m| m.frame.clone()).unwrap_or_default();
    s.insert("mineInside".into(), mine.inside.into());
    s.insert("mineBlocksDrawn".into(), mine.blocks.into());
    s.insert("mineTriangles".into(), mine.triangles.into());
    s.insert("minePart".into(), mine.part.into());
    // V10 W4B inside mode: the bunker's view this frame (inside, blocks drawn, triangles, part name)
    let bunker = world.bunker.as_ref().map(|b| b.frame()).cloned().unwrap_or_default();
    s.insert("bunkerInside".into(), bunker.inside.into());
    s.insert("bunkerBlocksDrawn".into(), bunker.blocks.into());
    s.insert("bunkerTriangles".into(), bunker.triangles.into());
    s.insert("bunkerPart".into(), bunker.part.into());
    // V10 W5 W4C inside mode: the sewers' view this frame (inside, blocks drawn, triangles, part name)
    let sewers = world.sewers.as_ref().map(|s| s.frame()).cloned().unwrap_or_default();
    s.insert("sewersInside".into(), sewers.inside.into());
    s.insert("sewersBlocksDrawn".into(), sewers.blocks.into());
    s.insert("sewersTriangles".into(), sewers.triangles.into());
    s.insert("sewersPart".into(), sewers.part.into());
    s.insert("subwayStation".into(), play.subway.station_id.clone().into());
    s.insert("subwayTunnel".into(), play.subway.tunnel_id.clone().into()); // R46b
    s.insert("safeHouseClaimed".into(), play.safe_house.state.claimed.into());
    s.insert("safeHouseLadderDown".into(), play.safe_house.state.ladder_down.into());
    let rescued = play.rescue.as_ref().map_or(0, |r| r.rescued_ids_sorted().len());
    s.insert("rescuedCount".into(), rescued.into());
    // Rope rail count: 1 with the ladder down, 0 up (the rail the streamer adds around the roof)
    let rails = world.streamer.as_ref().map_or(0, |st| st.extra_ladders.len());
    s.insert("safeHouseRails".into(), rails.into());
    let chasing = actors.zombies.as_ref().map_or(0, |z| {
        game::chasing::count_chasing_near(
            z.active().iter().map(|a| (a.position, a.is_chasing)),
            actors.player,
            play.safe_house.chase_radius_m(),
        )
    });
    s.insert("chasingZombies".into(), chasing.into());
    // R45 park and stadium: the horde's pure counts (inside + outside = total), its real zombies,
    // the spawn density at the player, and whether the player is in the park.
    let split = play.play.as_ref().and_then(|p| p.stadium_horde.split(play.hour));
    s.insert("stadiumHordeInside".into(), split.map_or(0, |v| v.inside).into());
    s.insert("stadiumHordeOutside".into(), split.map_or(0, |v| v.outside).into());
    let real = play.play.as_ref().map_or(0, |p| p.stadium_horde.real_count());
    s.insert("stadiumHordeReal".into(), real.into());
    let (mh_count, mh_total, mh_real, mh_near) = play.play.as_ref().map_or((0, 0, 0, 0), |p| {
        p.mega_herds
            .stats_counts(glam::Vec2::new(actors.player.x, actors.player.z))
    });
    s.insert("megaHerds".into(), mh_count.into());
    s.insert("megaHerdZombiesTotal".into(), mh_total.into());
    s.insert("megaHerdZombiesReal".into(), mh_real.into());
    s.insert("megaHerdsNear".into(), mh_near.into());
    let night = !(6.0..20.0).contains(&play.hour);
    let density = match (world.world_gen.as_ref(), play.play.as_ref().and_then(|p| p.metro_spawn_cfg()), actors.player_ctrl.as_ref()) {
        (Some(w), Some(cfg), Some(_)) => crate::play_metro::metro_profile_at(w, actors.player, night, cfg)
            .map_or(0.0, |p| p.density),
        _ => 0.0,
    };
    s.insert("metroDensity".into(), density.into());
    let in_park = world.world_gen.as_ref().and_then(|w| w.metro_layout()).and_then(world::metro::park::park_site)
        .is_some_and(|site| world::metro::park::park_contains(&site, glam::Vec2::new(actors.player.x, actors.player.z)));
    s.insert("inPark".into(), in_park.into());
    s.insert("bloodMarks".into(), render.blood_pool.marks().len().into());
    // R85: bullet holes on screen and live particles (sparks, smoke, dust, fire)
    s.insert("bulletHoles".into(), render.hole_fx.visible_count().into());
    s.insert("particlesLive".into(), render.particle_fx.live().into());
    // R88: puddle discs and footprints alive, and the ground wetness (0..1)
    s.insert("puddles".into(), render.wet.puddles.count().into());
    s.insert("footprints".into(), render.wet.footprints.count().into());
    // R89: grass fire cells burning now (flames included), char marks, and flame pools
    let fire = render.wet.fire.counts();
    s.insert("burningCells".into(), fire.burning.into());
    s.insert("burntCells".into(), fire.burnt.into());
    s.insert("firePools".into(), fire.pools.into());
    s.insert("wetness".into(), play.weather.as_ref().map_or(0.0, |w| w.wetness()).into());
    s.insert("hitPaused".into(), actors.hit_pause.is_paused().into());
    s
}

/// R84: doors, windows and barricades that broke this run.
pub fn breach_stats(play: &PlaySide) -> GameStats {
    let mut s = GameStats::new();
    // R84: doors, windows and barricades that broke this run, with seconds into the run and the scene's crowd size
    let breaks: Vec<serde_json::Value> = play
        .breach
        .broken
        .iter()
        .map(|(part, at)| serde_json::json!({ "part": part, "atSec": at }))
        .collect();
    s.insert("breachBroken".into(), breaks.into());
    s.insert("breachPushers".into(), play.breach.scene_pushers.into());
    if let Some((part, at)) = play.breach.broken.first() {
        println!("BREACH {part} broken at {at:.1} s with {} pushers", play.breach.scene_pushers.unwrap_or(0));
    }
    s
}

/// R83: attackers and targets by wall side, climbers, and the focus side.
pub fn siege_stats(world: &WorldState, actors: &ActorsState, play: &PlaySide) -> GameStats {
    let mut s = GameStats::new();
    if let (Some(play_state), Some(z)) = (&play.play, &actors.zombies)
        && (!z.siege_routes.is_empty() || play_state.camp.nights.attack_active())
    {
        let center = z.camp_center.unwrap_or(actors.player);
        let yaw = world
            .world_gen
            .as_ref()
            .and_then(|g| g.settlements().first())
            .map_or(0.0, |st| st.yaw);
        let positions: Vec<glam::Vec3> = z
            .list
            .iter()
            .filter(|q| !q.health.is_dead() && z.siege_routes.contains_key(&q.id))
            .map(|q| q.position)
            .collect();
        let pos_split = game::horde_tactics::count_by_side(&positions, center, yaw);
        let mut target_split = [0usize; 4];
        for r in z.siege_routes.values() {
            target_split[r.target_side.index()] += 1;
        }
        let climbers = z.pile_tracker.active_climber_count();
        let climbed_over = z.pile_tracker.climbed_over_count();
        let focus = play_state
            .camp
            .nights
            .attack_focus_side()
            .map_or("none", |f| f.key());
        s.insert(
            "siegeAttackersBySide".into(),
            serde_json::json!({
                "north": pos_split[0],
                "east": pos_split[1],
                "south": pos_split[2],
                "west": pos_split[3],
            }),
        );
        s.insert(
            "siegeTargetsBySide".into(),
            serde_json::json!({
                "north": target_split[0],
                "east": target_split[1],
                "south": target_split[2],
                "west": target_split[3],
            }),
        );
        s.insert("siegeClimbersActive".into(), climbers.into());
        s.insert("siegeClimbedOver".into(), climbed_over.into());
        s.insert("siegeFocusSide".into(), focus.into());
        if let Some(hint) = play_state.camp.nights.pre_siege_hint() {
            s.insert("siegePreHint".into(), hint.into());
        }
        println!(
            "SIEGE SPLIT focus={} pos=[N:{} E:{} S:{} W:{}] targets=[N:{} E:{} S:{} W:{}] climbers={} climbed_over={}",
            focus,
            pos_split[0], pos_split[1], pos_split[2], pos_split[3],
            target_split[0], target_split[1], target_split[2], target_split[3],
            climbers,
            climbed_over
        );
    }
    s
}
