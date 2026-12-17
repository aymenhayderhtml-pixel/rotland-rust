//! 3D world and scene rendering, skeletal animation poses, batching, and lighting.

use engine::{FrameTarget, Gpu};

use super::state::{ActorsState, AudioState, PlaySide, RenderState, SessionState, UiState, WorldState};

mod actors_pose;
mod beds;
mod boat_pose;
mod boats;
mod campfire;
mod cars;
mod debug_views;
mod emissive;
mod graphics;
mod lighting;
mod passes;
mod player_pose;
mod post;
mod prep;
mod ride_pose;
mod setup;
mod stream;
mod torches;
mod train;
mod vfx_batches;
mod world_props;

/// Renders the 3D scene: updates streamed chunks, prepares skeletal instances, sets lighting, and draws passes.
pub fn render_frame(
    gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder,
    render: &mut RenderState, world: &mut WorldState, actors: &mut ActorsState,
    play: &mut PlaySide, ui: &mut UiState, session: &mut SessionState, audio: &mut AudioState,
) {
    let setup::FrameParts { player_pose, beds, car_draw_states } =
        setup::prepare_frame(gpu, render, world, actors, play, ui, session, audio);
    let (Some(renderer), Some(streamer)) = (render.renderer.as_mut(), world.streamer.as_ref()) else {
        render.scratch_beds = beds;
        return;
    };
    // MINE-3: is the camera inside the mine (inside mode), and which mine blocks and lamps this frame needs.
    let mine_info = render.mine.as_ref().map(|m| m.frame_info(render.camera.position)).unwrap_or_default();
    // V10 W4A: the hospital inside world (entry #2) uses the same inside-mode consumers as the mine.
    let hospital_info = world
        .hospital
        .as_ref()
        .map(|h| h.frame_info(render.camera.position, session.time))
        .unwrap_or_default();
    // V10 W4B: the Sector 4 Bunker inside world (entry #3) uses the same inside-mode consumers.
    let bunker_info = world
        .bunker
        .as_ref()
        .map(|b| b.frame_info(render.camera.position, session.time))
        .unwrap_or_default();
    // V10 W5 W4C: the New Halden Sewers inside world (entry #4) use the same inside-mode consumers.
    let sewer_info = world
        .sewers
        .as_ref()
        .map(|s| s.frame_info(render.camera.position, session.time))
        .unwrap_or_default();
    // V10 W6 W4D: the Ruined Mall inside world (entry #5) uses the same inside-mode consumers.
    let mall_info = world
        .mall
        .as_ref()
        .map(|m| m.frame_info(render.camera.position, session.time))
        .unwrap_or_default();
    let inside_info: &crate::mine::MineFrameInfo =
        if hospital_info.inside { &hospital_info } else if bunker_info.inside { &bunker_info } else if sewer_info.inside { &sewer_info } else if mall_info.inside { &mall_info } else { &mine_info };
    let inside = inside_info.inside;
    // MINE-4C: the mine furniture is built once from the pack, then drawn like any prop.
    if let (Some(pack), Some(mine)) = (render.pack.as_ref(), render.mine.as_mut()) {
        mine.ensure_dressed(&gpu.device, pack, &mut render.library);
    }
    // V10 W4A: the hospital furniture and its blocks (uploaded and solid near the player).
    if let (Some(pack), Some(hospital)) = (render.pack.as_ref(), world.hospital.as_mut()) {
        hospital.ensure_dressed(&gpu.device, pack, &mut render.library);
    }
    if let Some(hospital) = world.hospital.as_mut() {
        hospital.pump(&gpu.device, &mut world.physics, actors.player);
        hospital.note_frame(&hospital_info, actors.player);
    }
    // V10 W4B: the bunker furniture and concrete blocks (uploaded and solid near the player).
    if let (Some(pack), Some(bunker)) = (render.pack.as_ref(), world.bunker.as_mut()) {
        bunker.ensure_dressed(&gpu.device, pack, &mut render.library);
    }
    if let Some(bunker) = world.bunker.as_mut() {
        bunker.pump(&gpu.device, &mut world.physics, actors.player);
        bunker.note_frame(&bunker_info, actors.player);
    }
    // V10 W5 W4C: the sewers furniture and brick blocks (uploaded and solid near the player).
    if let (Some(pack), Some(sewers)) = (render.pack.as_ref(), world.sewers.as_mut()) {
        sewers.ensure_dressed(&gpu.device, pack, &mut render.library);
    }
    if let Some(sewers) = world.sewers.as_mut() {
        sewers.pump(&gpu.device, &mut world.physics, actors.player);
        sewers.note_frame(&sewer_info, actors.player);
    }
    // V10 W6 W4D: the mall furniture and its blocks (uploaded and solid near the player).
    if let (Some(pack), Some(mall)) = (render.pack.as_ref(), world.mall.as_mut()) {
        mall.ensure_dressed(&gpu.device, pack, &mut render.library);
    }
    if let Some(mall) = world.mall.as_mut() {
        mall.pump(&gpu.device, &mut world.physics, actors.player);
        mall.note_frame(&mall_info, actors.player);
    }
    let bunker_props: Vec<crate::props::Placed> = world
        .bunker
        .as_ref()
        .map(|b| b.visible_props(&bunker_info).copied().collect())
        .unwrap_or_default();
    let sewer_props: Vec<crate::props::Placed> = world
        .sewers
        .as_ref()
        .map(|s| s.visible_props(&sewer_info).copied().collect())
        .unwrap_or_default();
    let mine_props: Vec<crate::props::Placed> = render
        .mine
        .as_ref()
        .map(|m| m.visible_props(&mine_info).copied().collect())
        .unwrap_or_default();
    let hospital_props: Vec<crate::props::Placed> = world
        .hospital
        .as_ref()
        .map(|h| h.visible_props(&hospital_info).copied().collect())
        .unwrap_or_default();
    let mall_props: Vec<crate::props::Placed> = world
        .mall
        .as_ref()
        .map(|m| m.visible_props(&mall_info).copied().collect())
        .unwrap_or_default();
    // V10 P3 RB: the story notes and tapes of the inside worlds, drawn where they lie.
    let story_props: Vec<crate::props::Placed> = match play.play.as_mut() {
        Some(ps) => ps.main_quest.dressed_props(
            &gpu.device,
            render.pack.as_ref(),
            &mut render.library,
            world,
            render.mine.as_ref(),
        ),
        None => Vec::new(),
    };
    // V3 W6: the mystery's notes and symbols, placed by their territory or inside world.
    let mystery_props: Vec<crate::props::Placed> = match play.play.as_mut() {
        Some(ps) => ps.mystery.dressed_props(&gpu.device, render.pack.as_ref(), &mut render.library, |at, pos| {
            crate::mystery_play::world_point(play.region_play.cfg.as_ref(), world, render.mine.as_ref(), at, pos)
        }),
        None => Vec::new(),
    };
    // V3 W6: the Hollow's door and heart spots (once the mine is built); E opens the door.
    if let (Some(ps), Some(mine)) = (play.play.as_mut(), render.mine.as_mut()) {
        ps.mystery.hollow_at = mine.hollow_points();
        if ps.mystery.hollow.opened {
            mine.open_hollow_door();
        }
    }
    // Inside mode drops every chunk prop, bench and gunsmith prop (take(0) of their lists).
    let props_limit = if inside { 0 } else { usize::MAX };
    // Inside the hospital, the bunker, the sewers or the mall the mine is neither pumped nor drawn this frame.
    let mine_for_draw = if hospital_info.inside || bunker_info.inside || sewer_info.inside || mall_info.inside { None } else { render.mine.as_mut() };
    let mut items = world_props::prepare_items_and_props(
        gpu, streamer,
        world_props::WorldPropsCtx {
            metro: play.metro.as_mut(), world_gen: world.world_gen.as_ref(), physics: &mut world.physics,
            player: actors.player, bones: &mut render.bones, pack: render.pack.as_ref(),
            library: &mut render.library, ground_detail: &mut render.ground_detail, gunsmith_world: &mut actors.gunsmith_world,
        },
        mine_for_draw,
        inside_info,
    );
    if let Some(hospital) = world.hospital.as_ref() {
        items.extend(hospital.draw_items(&hospital_info, actors.player));
    }
    if let Some(bunker) = world.bunker.as_ref() {
        items.extend(bunker.draw_items(&bunker_info, actors.player));
    }
    if let Some(sewers) = world.sewers.as_ref() {
        items.extend(sewers.draw_items(&sewer_info, actors.player));
    }
    if let Some(mall) = world.mall.as_ref() {
        items.extend(mall.draw_items(&mall_info, actors.player));
    }
    // MINE-5: ore rocks are added after the limit, so inside mode still draws them
    let ore_placed = match (world.ore.as_ref(), render.pack.as_ref()) {
        (Some(ore), Some(pack)) => crate::mine::ore::placed(ore, play.clock.day.max(0) as u32, &gpu.device, pack, &mut render.library),
        _ => Vec::new(),
    };
    // V10 W4 Z3: plague nests are drawn like props (destroyed ones are skipped)
    let nest_placed = match render.pack.as_ref() {
        Some(pack) => play.nests.placed(&gpu.device, pack, &mut render.library),
        None => Vec::new(),
    };
    // V10 W5 W7: radio towers are drawn like props
    let tower_placed = match render.pack.as_ref() {
        Some(pack) => play.towers.placed(&gpu.device, pack, &mut render.library),
        None => Vec::new(),
    };
    // V10 W5 B3: placed traps are drawn like props too
    let trap_placed = match render.pack.as_ref() {
        Some(pack) => play.traps.placed(&gpu.device, pack, &mut render.library),
        None => Vec::new(),
    };
    // V10 W5 V4: the hand cart and the trailer are drawn like props, where they stand
    let cart_placed = if inside {
        Vec::new()
    } else {
        match (render.pack.as_ref(), actors.carts.as_ref()) {
            (Some(pack), Some(carts)) => carts.placed(&gpu.device, pack, &mut render.library),
            _ => Vec::new(),
        }
    };
    // V10 W4 B4: claimed safehouses draw their flag and storage chest
    let claim_placed = match (play.play.as_ref(), render.pack.as_ref()) {
        (Some(play_state), Some(pack)) => play_state.claims.placed(&gpu.device, pack, &mut render.library),
        _ => Vec::new(),
    };
    // v3.1 K1: the death bag lies where the player fell
    let death_bag_placed = match (play.play.as_ref(), render.pack.as_ref()) {
        (Some(play_state), Some(pack)) => crate::death_bag::placed(play_state.death_bag.as_ref(), &gpu.device, pack, &mut render.library),
        _ => Vec::new(),
    };
    // V10 P3 RF: freed towns draw their outpost stall and supply crates
    let reclaim_placed = match render.pack.as_ref() {
        Some(pack) => play.reclaim.placed(&gpu.device, pack, &mut render.library),
        None => Vec::new(),
    };
    // V10 P3 RE: the wild and penned livestock and the set snares are drawn like props.
    let livestock_placed = if inside {
        Vec::new()
    } else {
        match render.pack.as_ref() {
            Some(pack) => crate::livestock::placed(&play.livestock, world, &gpu.device, pack, &mut render.library, session.time),
            None => Vec::new(),
        }
    };
    // V10 P3 RE: vines on house and ruin walls grow with the world age.
    let vine_placed = if inside {
        Vec::new()
    } else {
        match (render.pack.as_ref(), world.world_gen.as_ref()) {
            (Some(pack), Some(world_gen)) => {
                play.world_aging.vine_props(&gpu.device, pack, &mut render.library, world_gen, actors.player)
            }
            _ => Vec::new(),
        }
    };
    let placed = world_props::collect_placed(
        streamer, &beds, play.play.as_ref(), session.bench.as_ref(), &actors.gunsmith_world, &render.ground_detail,
    )
    .take(props_limit)
    .chain(ore_placed.iter())
    .chain(nest_placed.iter())
    .chain(tower_placed.iter())
    .chain(trap_placed.iter())
    .chain(cart_placed.iter())
    .chain(claim_placed.iter())
    .chain(death_bag_placed.iter())
    .chain(reclaim_placed.iter())
    .chain(livestock_placed.iter())
    .chain(vine_placed.iter())
    .chain(mine_props.iter())
    .chain(hospital_props.iter())
    .chain(bunker_props.iter())
    .chain(sewer_props.iter())
    .chain(mall_props.iter())
    .chain(story_props.iter())
    .chain(mystery_props.iter());
    // V10 W5 B3: flare lights share the lamp budget with the powered floodlights.
    let mut trap_and_power_lights = play.power.lights.clone();
    trap_and_power_lights.extend(play.traps.lights.iter().copied());
    // V10 W6 C4: burning flares share the same small-light budget.
    if let Some(p) = play.play.as_ref() {
        trap_and_power_lights.extend(p.gadgets.lights.iter().copied());
    }
    let (mut lighting, small) = lighting::build_lighting(
        lighting::LightingCtx {
            camera: &mut render.camera, flashlight_on: render.flashlight_on, aiming: ui.right_held,
            car_markers: render.car_markers,
            gun_feel: &render.gun_feel, explosion_view: &render.explosion_view, library: &render.library,
            lamp_count: render.lamp_count, lamp_dead: &|p| play.world_aging.lamp_dead(p), view: render.view, lamp_debug: &mut render.lamp_debug, world_gen: world.world_gen.as_ref(),
            actors, play_hour: play.hour, season_snow: play.seasons.snow(), blizzard_strength: play.blizzard.strength(), play_weather: play.weather.as_ref(), play_sky: play.sky.as_ref(),
            play_metro: play.metro.as_ref(), play_subway: &mut play.subway, play_hint_text: &mut play.hint_text,
            play_state: play.play.as_ref(), power_lights: trap_and_power_lights.as_slice(), session, mine: inside_info,
        },
        &mut items, placed.clone(),
    );
    drop(placed);
    debug_views::update_debug_views(
        &ui.dev_panel, render.camera.position, actors, play, world.world_gen.as_ref(),
        &mut world.nav, &mut render.zombie_views, &mut render.nav_debug,
    );
    let occlusion_on = !render.occlusion_disabled && crate::view_cull::config().occlusion;
    let occluders = world_props::collect_occluders(
        streamer,
        &render.library,
        render.camera.position,
        occlusion_on && !inside,
    );
    let groups = world_props::collect_groups(
        streamer, &beds, play.play.as_ref(), session.bench.as_ref(), &actors.gunsmith_world, &render.ground_detail,
    )
    .take(props_limit)
    .chain(ore_placed.iter().map(crate::props::PropGroup::One))
    .chain(nest_placed.iter().map(crate::props::PropGroup::One))
    .chain(cart_placed.iter().map(crate::props::PropGroup::One))
    .chain(claim_placed.iter().map(crate::props::PropGroup::One))
    .chain(death_bag_placed.iter().map(crate::props::PropGroup::One))
    .chain(livestock_placed.iter().map(crate::props::PropGroup::One))
    .chain(vine_placed.iter().map(crate::props::PropGroup::One))
    .chain(mine_props.iter().map(crate::props::PropGroup::One))
    .chain(hospital_props.iter().map(crate::props::PropGroup::One))
    .chain(bunker_props.iter().map(crate::props::PropGroup::One))
    .chain(sewer_props.iter().map(crate::props::PropGroup::One))
    .chain(mall_props.iter().map(crate::props::PropGroup::One))
    .chain(story_props.iter().map(crate::props::PropGroup::One))
    .chain(mystery_props.iter().map(crate::props::PropGroup::One));
    let (mut main, mut shadow) = world_props::build_batches(
        &render.library, groups, &occluders, occlusion_on, &mut render.occlusion, &render.camera,
        target.aspect(), &renderer.shadows, &lighting,
        crate::props::lod::LodScale { range: render.view.lod_scale, detail: render.view.detail_scale },
    );
    // Hands go to the bike or saddle goals only while riding those (F1-HANDS); the riders set them below
    if let Some(pv) = actors.player_visual.as_mut() {
        // Pulling the hand cart: both hands on its grips (Issue 014)
        let on_foot = actors.riding.is_none();
        let cart = actors.carts.as_ref().filter(|_| on_foot).zip(player_pose).and_then(|(c, p)| c.hand_goals(p.position, p.yaw));
        pv.animator.set_hand_goals(cart);
    }
    if let Some((car_world, steer, flipped)) = player_pose::driven_car(actors) {
        player_pose::pose_car(
            &mut actors.player_visual, player_pose, car_world, steer, flipped,
            session.last_dt, &mut render.bones, &mut main, &mut shadow,
        );
    } else if let Some((bike_world, steer)) = player_pose::driven_bike(actors) {
        player_pose::pose_bike(
            &mut actors.player_visual, player_pose, bike_world, steer,
            session.last_dt, &mut render.bones, &mut main, &mut shadow,
        );
    } else if let Some(seat) = boat_pose::rower_seat(actors, world) {
        player_pose::pose_rower(
            &mut actors.player_visual, player_pose, seat, session.last_dt, &mut render.bones, &mut main, &mut shadow,
        );
    } else if let Some((seat, clip)) = ride_pose::rider_seat(actors) {
        let upper = ride_pose::upper_clip(actors, play, render.gun_feel.just_fired());
        player_pose::pose_rider(
            &mut actors.player_visual, player_pose, seat, clip, upper,
            actors.hit_pause.is_paused(), session.last_dt, &mut render.bones, &mut main, &mut shadow,
        );
    } else {
        player_pose::pose_on_foot(
            player_pose::OnFootCtx {
                player_visual: &mut actors.player_visual, player_pose, player: actors.player,
                combat: actors.combat.as_ref(), camera_rig: actors.camera_rig.as_ref(),
                backpack_view: actors.backpack_view.as_ref(), fp_sway: actors.fp_sway,
                hit_paused: actors.hit_pause.is_paused(), physics: &world.physics, camera: &render.camera,
                bones: &mut render.bones, attachment_view: render.attachment_view.as_ref(),
                play_state: play.play.as_ref(), session,
            },
            &mut main, &mut shadow,
        );
    }
    let gore_draws = actors_pose::pose_actors(
        actors_pose::ActorsPoseCtx {
            camp_npcs: actors.camp_npcs.as_ref(), rescue_view: actors.rescue_view.as_ref(),
            gunsmith_world: &actors.gunsmith_world, zombies: actors.zombies.as_ref(),
            wildlife: actors.wildlife.as_ref(), dogs: actors.dogs.as_ref(),
            horses: actors.horses.as_ref(), team_models: actors.team_models.as_ref(),
            raider_models: actors.raider_models.as_ref(),
            player: actors.player, play, camera_pos: render.camera.position, bones: &mut render.bones,
            lod_scale: render.view.lod_scale, mine: inside_info,
            world_gen: world.world_gen.as_deref(),
        },
        &mut main, &mut shadow,
    );
    vfx_batches::push_vfx(
        gpu,
        vfx_batches::VfxCtx {
            campfire_meshes: render.campfire_meshes.as_ref(), play, play_state: play.play.as_ref(), small: &small,
            car_draw_states: &car_draw_states, car_markers: render.car_markers,
            car_emissives: &mut render.car_emissives, car_smoke: &mut render.car_smoke,
            gun_feel: &mut render.gun_feel, explosion_view: &mut render.explosion_view,
            blood_pool: &render.blood_pool, hit_feel_cfg: &actors.hit_feel_cfg,
            blood_scratch: &mut render.blood_scratch, blood_splat: &mut render.blood_splat,
            hole_fx: &mut render.hole_fx, wet: &mut render.wet, gore_view: &mut render.gore_view,
            gore_draws: &gore_draws, pack: render.pack.as_ref(), metro_life: &mut render.metro_life,
            player: actors.player, time: session.time,
        },
        &mut main, &mut shadow,
    );
    crate::war_smoke::fill_particle_fx(
        &mut render.particle_fx,
        &play.region_play,
        world.world_gen.as_deref(),
        play.hour,
        session.time,
        actors.player,
        inside || play.subway.underground,
    );
    let post_params = post::post_params(play, session, &mut lighting);
    passes::draw_passes(
        gpu, target, encoder,
        passes::DrawPassesCtx {
            renderer, camera: &render.camera, bones: &render.bones, boats: actors.boats.as_ref(),
            player: actors.player, sky: play.sky.as_ref(), underground: play.subway.underground,
            weather: &mut play.weather, world, session, particle_fx: &mut render.particle_fx,
            post: render.post.as_ref(), post_options: &render.post_options, post_params,
            mine_inside: inside,
            blizzard: play.blizzard.strength() > 0.0,
        },
        lighting, items, main, shadow,
    );
    if let (Some(bench), Some(r)) = (session.bench.as_mut(), render.renderer.as_ref()) {
        bench.step_frame(session.last_dt, &r.last, &mut session.quit);
    }
    render.scratch_beds = beds;
}
