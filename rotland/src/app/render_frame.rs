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
    // MINE-4C: the mine furniture is built once from the pack, then drawn like any prop.
    if let (Some(pack), Some(mine)) = (render.pack.as_ref(), render.mine.as_mut()) {
        mine.ensure_dressed(&gpu.device, pack, &mut render.library);
    }
    let mine_props: Vec<crate::props::Placed> = render
        .mine
        .as_ref()
        .map(|m| m.visible_props(&mine_info).copied().collect())
        .unwrap_or_default();
    // Inside mode drops every chunk prop, bench and gunsmith prop (take(0) of their lists).
    let props_limit = if mine_info.inside { 0 } else { usize::MAX };
    let mut items = world_props::prepare_items_and_props(
        gpu, streamer,
        world_props::WorldPropsCtx {
            metro: play.metro.as_mut(), world_gen: world.world_gen.as_ref(), physics: &mut world.physics,
            player: actors.player, bones: &mut render.bones, pack: render.pack.as_ref(),
            library: &mut render.library, ground_detail: &mut render.ground_detail, gunsmith_world: &mut actors.gunsmith_world,
        },
        render.mine.as_mut(),
        &mine_info,
    );
    // MINE-5: ore rocks are added after the limit, so inside mode still draws them
    let ore_placed = match (world.ore.as_ref(), render.pack.as_ref()) {
        (Some(ore), Some(pack)) => crate::mine::ore::placed(ore, play.clock.day.max(0) as u32, &gpu.device, pack, &mut render.library),
        _ => Vec::new(),
    };
    let placed = world_props::collect_placed(
        streamer, &beds, play.play.as_ref(), session.bench.as_ref(), &actors.gunsmith_world, &render.ground_detail,
    )
    .take(props_limit)
    .chain(ore_placed.iter())
    .chain(mine_props.iter());
    let (mut lighting, small) = lighting::build_lighting(
        lighting::LightingCtx {
            camera: &mut render.camera, flashlight_on: render.flashlight_on, car_markers: render.car_markers,
            gun_feel: &render.gun_feel, explosion_view: &render.explosion_view, library: &render.library,
            lamp_count: render.lamp_count, view: render.view, lamp_debug: &mut render.lamp_debug, world_gen: world.world_gen.as_ref(),
            actors, play_hour: play.hour, season_snow: play.seasons.snow(), play_weather: play.weather.as_ref(), play_sky: play.sky.as_ref(),
            play_metro: play.metro.as_ref(), play_subway: &mut play.subway, play_hint_text: &mut play.hint_text,
            play_state: play.play.as_ref(), power_lights: play.power.lights.as_slice(), session, mine: &mine_info,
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
        occlusion_on && !mine_info.inside,
    );
    let groups = world_props::collect_groups(
        streamer, &beds, play.play.as_ref(), session.bench.as_ref(), &actors.gunsmith_world, &render.ground_detail,
    )
    .take(props_limit)
    .chain(ore_placed.iter().map(crate::props::PropGroup::One))
    .chain(mine_props.iter().map(crate::props::PropGroup::One));
    let (mut main, mut shadow) = world_props::build_batches(
        &render.library, groups, &occluders, occlusion_on, &mut render.occlusion, &render.camera,
        target.aspect(), &renderer.shadows, &lighting, render.view.lod_scale,
    );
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
            lod_scale: render.view.lod_scale, mine: &mine_info,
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
    let post_params = post::post_params(play, session, &mut lighting);
    passes::draw_passes(
        gpu, target, encoder,
        passes::DrawPassesCtx {
            renderer, camera: &render.camera, bones: &render.bones, boats: actors.boats.as_ref(),
            player: actors.player, sky: play.sky.as_ref(), underground: play.subway.underground,
            weather: &mut play.weather, world, session, particle_fx: &mut render.particle_fx,
            post: render.post.as_ref(), post_options: &render.post_options, post_params,
            mine_inside: mine_info.inside,
        },
        lighting, items, main, shadow,
    );
    if let (Some(bench), Some(r)) = (session.bench.as_mut(), render.renderer.as_ref()) {
        bench.step_frame(session.last_dt, &r.last, &mut session.quit);
    }
    render.scratch_beds = beds;
}
