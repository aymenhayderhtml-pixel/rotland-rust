//! 3D world and scene rendering, skeletal animation poses, batching, and lighting.

use engine::render::DrawItem;
use engine::FrameTarget;
use engine::Gpu;
use glam::{Mat4, Vec3};

use super::state::{ActorsState, AudioState, PlaySide, RenderState, SessionState, UiState, WorldState};
use crate::{car_lights, fp_weapon, light};

mod beds;
mod boat_pose;
mod boats;
mod ride_pose;
mod campfire;
mod cars;
mod emissive;
mod graphics;
mod post;
mod prep;
mod stream;
mod torches;

/// Renders the 3D scene: updates streamed chunks, prepares skeletal instances, sets lighting, and draws passes.
pub fn render_frame(
    gpu: &Gpu,
    target: &FrameTarget,
    encoder: &mut wgpu::CommandEncoder,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &mut SessionState,
    audio: &mut AudioState,
) {
    graphics::apply(render, world, ui, session);
    // R86: the ragdoll cap follows the graphics preset (none on Low).
    let quality = graphics::quality_name(ui, session);
    if let Some(z) = actors.zombies.as_mut() {
        z.ragdolls.set_quality(quality);
    }
    let player_pose = prep::bench_and_pose(gpu, render, world, actors, play, ui, session, audio);
    if ui.dev_panel.reload_wanted {
        ui.dev_panel.reload_wanted = false;
        let msg = crate::hot_reload::run(&mut ui.dev_panel.data_store, render.post.as_mut(), &gpu.device);
        log::info!("{msg}");
        ui.dev_panel.status_msg = Some(msg);
    }
    // R73: the free-fly camera, else a scene's fixed camera, replaces the game camera for this frame.
    render.camera = super::free_fly_glue::draw_camera(&ui.dev_panel, crate::scene::active_camera().as_ref(), render.camera);
    stream::stream_world(gpu, render, world, play, actors);
    // Farm beds, cars, toxic puffs and base building go into the placed list, in this order
    let mut beds = std::mem::take(&mut render.scratch_beds);
    beds.clear();
    beds::farm_beds(gpu, render, play, &mut beds);
    torches::torch_parts(gpu, render, play, &mut beds);
    let car_draw_states = cars::car_parts(gpu, render, actors, &mut beds);
    boats::boat_parts(gpu, render, actors, world, &mut beds);
    boat_pose::oar_parts(gpu, render, actors, world, session.play_time, &mut beds);
    ride_pose::saddle_parts(gpu, render, actors, &mut beds);
    beds::toxic_puffs(gpu, render, &mut beds);
    beds::base_parts(gpu, render, play, actors, world, &mut beds);
    let (Some(renderer), Some(streamer)) = (render.renderer.as_mut(), world.streamer.as_ref()) else {
        render.scratch_beds = beds;
        return;
    };
    if let (Some(metro), Some(generator)) = (play.metro.as_mut(), world.world_gen.as_ref()) {
        metro.update_skyline(&gpu.device, generator, streamer, actors.player);
    }
    let mut items: Vec<DrawItem> = streamer
        .chunks_in_order()
        .into_iter()
        .flat_map(|c| {
            let ground = DrawItem { mesh: &c.ground, offset: c.origin, fog_scale: 1.0 };
            let curbs = c.curbs.as_ref().map(|mesh| DrawItem { mesh, offset: glam::Vec3::ZERO, fog_scale: 1.0 });
            std::iter::once(ground).chain(curbs)
        })
        .collect();
    // Joint 0 is the identity: static instanced props use it
    render.bones.clear();
    render.bones.push(Mat4::IDENTITY);
    let empty_bench = [];
    let bench_placed: &[crate::props::Placed] = session
        .bench
        .as_ref()
        .map(|b| b.placed_instances.as_slice())
        .unwrap_or(&empty_bench);
    let empty_upgrade = [];
    let upgrade_placed: &[crate::props::Placed] = play
        .play
        .as_ref()
        .map(|p| p.camp.upgrade_view.placed())
        .unwrap_or(&empty_upgrade);
    if let (Some(pack), Some(world_gen)) = (render.pack.as_ref(), world.world_gen.as_ref()) {
        render.ground_detail.update(
            &gpu.device,
            pack,
            &mut render.library,
            world_gen,
            streamer,
            actors.player,
        );
    }
    if let Some(pack) = render.pack.as_ref() {
        actors
            .gunsmith_world
            .ensure_bench_placed(&gpu.device, pack, &mut render.library);
        // Dealer props and test scenes get their colliders and drawn instances (R52-10)
        actors
            .gunsmith_world
            .flush_scenery(&gpu.device, pack, &mut render.library, &mut world.physics);
    }
    let gunsmith_bench = actors.gunsmith_world.bench_placed();
    let placed = streamer
        .chunks_in_order()
        .into_iter()
        .flat_map(|c| c.placed.iter())
        .chain(beds.iter())
        .chain(upgrade_placed.iter())
        .chain(bench_placed.iter())
        .chain(gunsmith_bench)
        .chain(actors.gunsmith_world.scenery_placed().iter())
        .chain(render.ground_detail.placed().iter());
    if let Some(rig) = actors.camera_rig.as_ref()
        && session.anim_shot.pose.is_none()
    {
        rig.apply_kick(&mut render.camera);
    }
    let spot = render.flashlight_on.then(|| {
        // Held at the camera, pointing where it looks (Godot hangs it on the camera)
        light::flashlight(render.camera.position, render.camera.forward())
    });
    let mut lighting = if let (Some(weather), Some(generator)) =
        (play.weather.as_ref(), world.world_gen.as_ref())
    {
        let wl = weather.light_overrides(actors.player, generator);
        light::at_hour_weather(play.hour, spot, wl)
    } else {
        light::at_hour(play.hour, spot)
    };
    // R75: wind for the sway of grass, bushes and leaves (time, weather wind; data/wind.json).
    let wind_now = play.weather.as_ref().map_or([0.0, 0.0], |w| [w.state.wind.x, w.state.wind.y]);
    (lighting.wind, lighting.wind2) = rotland_ui::wind::cached().uniforms(session.time, wind_now);
    // R88: wet ground darkens (data/wetness.json wet_look_darken)
    lighting.wetness = play.weather.as_ref().map_or(0.0, |w| w.wet_darken());
    if let (Some(sky), Some(generator)) = (play.sky.as_ref(), world.world_gen.as_ref()) {
        sky.apply_biome_fog(&mut lighting, actors.player, generator);
    }
    // New Halden's grey-green haze near the city, then the far skyline (main pass only, see fog_scale)
    if let (Some(metro), Some(generator)) = (play.metro.as_ref(), world.world_gen.as_ref()) {
        crate::metro_haze::apply(
            &mut lighting,
            actors.player,
            generator.metro_layout().map(|l| &l.site),
            &metro.haze,
        );
    }
    // After the haze: high cameras (rooftops) see farther
    if let Some(generator) = world.world_gen.as_ref() {
        let cam = render.camera.position;
        light::lift_fog_for_height(&mut lighting, cam.y - generator.height(cam.x, cam.z));
    }
    // R46a: underground the sun and sky go dark; the flashlight is the only light. Shows the
    // "Too dark" hint once per descent when the flashlight is off.
    if let Some(text) = play.subway.update(world.world_gen.as_deref(), actors.player, render.flashlight_on) {
        play.hint_text = Some(text);
    }
    if play.subway.underground
        && let Some(cfg) = play.subway.dark_config()
    {
        crate::light_underground::underground_lighting(&mut lighting, cfg);
    }
    if let Some(metro) = play.metro.as_ref() {
        let fog_scale = crate::metro_play::skyline_fog_scale(metro.haze.skyline_fog_end, lighting.fog_end);
        items.extend(metro.skyline.draw_items(fog_scale));
    }
    // The nearest car with its lights on lights the road (Godot CarLights); the renderer has 3 spots
    if let Some(cars) = &actors.cars
        && let Some(car) = cars
            .live_cars()
            .filter(|c| c.lights_on)
            .min_by(|a, b| {
                a.body
                    .position
                    .distance(actors.player)
                    .total_cmp(&b.body.position.distance(actors.player))
            })
    {
        let [l, r] = car_lights::headlight_spots(
            car.draw_state().world_matrix,
            render.car_markers.headlight_l,
            render.car_markers.headlight_r,
            true,
            &cars.config,
        );
        lighting.spots[1] = l;
        lighting.spots[2] = r;
    }
    if let Some(flash) = render.gun_feel.flash_light() {
        light::add_flash_light(&mut lighting, flash);
    }
    if let Some(flash) = render.explosion_view.flash_light()
        && let Some(slot) = lighting.spots.iter_mut().find(|s| s.is_none())
    {
        *slot = Some(flash);
    }
    // R76: small lights at night (campfires, street lamps, burning cars), nearest first, from the same placed props
    let camp_fires = play.play.as_ref().map(|p| p.camp.campfires.campfires()).unwrap_or(&[]);
    let small = crate::lamp_view::frame_lights(
        &render.library,
        placed.clone(),
        camp_fires,
        play.hour,
        session.time,
        render.camera.position,
        render.lamp_count,
    );
    for (dst, src) in lighting.lamps.iter_mut().zip(small.lights.iter()) {
        *dst = Some(*src);
    }
    render.lamp_debug = small.lights.iter().map(|l| (l.position, l.range)).collect();
    // R78: F1 zombie views, filled only while one is on
    let flags = crate::zombies::debug_views::ViewFlags {
        colliders: ui.dev_panel.zombie_colliders,
        flow: ui.dev_panel.zombie_flow,
        lod: ui.dev_panel.zombie_lod,
        influence: ui.dev_panel.zombie_influence,
        herd_routes: ui.dev_panel.zombie_herd_routes,
        tactics: ui.dev_panel.zombie_tactics,
    };
    match actors.zombies.as_ref() {
        Some(z) if flags.any() => z.fill_debug_views(actors.player, flags, 0.35, &mut render.zombie_views),
        _ => render.zombie_views.clear(),
    }
    if ui.dev_panel.zombie_herd_routes
        && let Some(play_state) = play.play.as_ref()
    {
        let (routes, markers) = play_state
            .mega_herds
            .debug_overlay(render.camera.position, world.world_gen.as_deref());
        render.zombie_views.herd_routes = routes;
        render.zombie_views.herd_markers = markers;
    }
    if ui.dev_panel.nav_paths {
        world.nav.fill_debug_snapshot(actors, play.companions.as_ref(), &mut render.nav_debug);
    } else {
        render.nav_debug = Default::default();
    }
    let shadows_on = renderer.shadows.enabled && lighting.sun_energy > 0.01;
    let sun_frustum = shadows_on.then(|| {
        let light_vp = engine::render::shadow::light_view_proj(
            &render.camera,
            lighting.sun_toward,
            &renderer.shadows,
        );
        engine::render::frustum::Frustum::from_view_proj(&light_vp)
    });
    let (mut main, mut shadow) = render.library.batches(
        placed,
        &render.camera,
        target.aspect(),
        renderer.shadows.distance,
        sun_frustum.as_ref(),
    );
    let driven_car = actors.riding.car_id().and(actors.cars.as_ref()).and_then(|c| c.driven_car()).map(|car| {
        let world = Mat4::from_rotation_translation(car.body.rotation, car.body.position);
        (world, car.body.steer_angle, car.body.is_flipped())
    });
    if let Some((car_world, steer, flipped)) = driven_car {
        if let (Some(pv), Some(pose)) = (actors.player_visual.as_mut(), player_pose)
            && !pose.first_person
        {
            pv.animator.set_car(true, steer, flipped);
            let cfg = humanoid::car_anim::CarAnimConfig::load_shared();
            let seat = humanoid::car_anim::seat_world(car_world, cfg);
            let loco = humanoid::Locomotion {
                speed: 0.0, // new: DECISIONS 2026-11-24
                on_floor: true,
                crouching: false,
            };
            let (body, _weapon) =
                pv.pose_world(session.last_dt, seat, loco, &mut render.bones, false);
            main.push(engine::render::SkinnedBatch {
                mesh: body.mesh,
                instances: body.instances.clone(),
            });
            shadow.push(body);
        }
    } else if let Some(seat) = boat_pose::rower_seat(actors, world) {
        // Rowing: seated in the boat facing the stern, playing the rowing clip (R49-06b)
        if let (Some(pv), Some(pose)) = (actors.player_visual.as_mut(), player_pose)
            && !pose.first_person
        {
            boat_pose::drive_seat_clip(&mut pv.animator, seat.clip);
            let loco = humanoid::Locomotion {
                speed: 0.0,
                on_floor: true,
                crouching: false,
            };
            let (body, _weapon) =
                pv.pose_world(session.last_dt, seat.world, loco, &mut render.bones, false);
            main.push(engine::render::SkinnedBatch {
                mesh: body.mesh,
                instances: body.instances.clone(),
            });
            shadow.push(body);
        }
    } else if let Some((seat, clip)) = ride_pose::rider_seat(actors) {
        // On the owner's horse: seated on the saddle joint, playing the rider clip for the gait (R52-07b)
        let hit_paused = actors.hit_pause.is_paused();
        let upper = ride_pose::upper_clip(actors, play, render.gun_feel.just_fired());
        if let (Some(pv), Some(pose)) = (actors.player_visual.as_mut(), player_pose)
            && !pose.first_person
        {
            boat_pose::drive_seat_clip(&mut pv.animator, clip);
            pv.animator.set_aim_pose(upper);
            let loco = humanoid::Locomotion {
                speed: 0.0,
                on_floor: true,
                crouching: false,
            };
            // The weapon is drawn in the rider's hand (R53-11: the saddle fight shows the pistol or knife)
            let anim_dt = if hit_paused { 0.0 } else { session.last_dt };
            let (body, weapon) =
                pv.pose_world(anim_dt, seat, loco, &mut render.bones, true);
            main.push(engine::render::SkinnedBatch {
                mesh: body.mesh,
                instances: body.instances.clone(),
            });
            shadow.push(body);
            if let Some(w) = weapon {
                main.push(engine::render::SkinnedBatch {
                    mesh: w.mesh,
                    instances: w.instances.clone(),
                });
                shadow.push(w);
            }
        }
    } else if let (Some(pv), Some(pose)) = (actors.player_visual.as_mut(), player_pose) {
        pv.animator.set_car(false, 0.0, false); // new: DECISIONS 2026-11-24
        let loco = humanoid::Locomotion {
            speed: pose.horizontal_speed,
            on_floor: pose.on_floor,
            crouching: pose.crouching,
        };
        pv.animator.set_move_velocity(pose.velocity, pose.yaw);
        // The first-person body only casts a shadow, so the posture layers stay off there.
        let pose_frozen = session.anim_shot.is_pose_frozen();
        if !pose.first_person && !pose_frozen {
            pv.animator.set_posture(
                pose.horizontal_speed,
                pose.crouching,
                pose.sprinting,
                pose.stamina_frac,
            );
            let health_frac = actors.combat.as_ref().map_or(1.0, |c| {
                if c.health.max() > 0.0 {
                    c.health.current() / c.health.max()
                } else {
                    1.0
                }
            });
            pv.animator.set_health(health_frac);
        }
        if !pose.first_person && !pose_frozen {
            pv.animator.set_water(pose.water_depth, pose.swimming, pose.horizontal_speed, pose.stamina_frac);
            pv.animator.set_ladder(pose.climbing, pose.on_rungs, pose.position.y);
            pv.animator.set_incline(pose.position, pose.on_floor && !pose.swimming && !pose.climbing);
        }
        if pose.on_floor && !pose.first_person && !pose.swimming && !pose_frozen {
            let physics = &world.physics;
            let (up, down) = {
                let c = humanoid::foot_ik::FootIkConfig::load_shared();
                (c.ray_up, c.ray_down)
            };
            pv.update_foot_ground(pose.position, pose.yaw, |p| {
                physics
                    .raycast(Vec3::new(p.x, pose.position.y + up, p.z), Vec3::NEG_Y, up + down)
                    .map(|h| humanoid::foot_ik::GroundHit { point: h.point, normal: h.normal })
            });
        }
        // The player's yaw already uses the model's facing (checked in a screenshot: no extra turn)
        let hit_paused = actors.hit_pause.is_paused();
        let anim_dt = if pose_frozen || hit_paused { 0.0 } else { session.last_dt };
        let (base, weapon_world) = pv.update_pose(anim_dt, pose.position, pose.yaw, loco, &mut render.bones);
        let (body, weapon) = pv.build_pose(pose.position, pose.yaw, base, weapon_world);
        // A wall close behind the third-person camera would put the camera inside the body: the
        // body, its weapon and backpack are not drawn then (their shadows stay). R47-03.
        let hide_body = !pose.first_person
            && actors.camera_rig.as_ref().is_some_and(|rig| {
                game::camera_rig::body_hidden(rig.spring_length_at(&actors.player, &world.physics))
            });
        // First person: the body only casts its shadow (like Godot's shadows-only body)
        if !pose.first_person {
            if !hide_body {
                main.push(engine::render::SkinnedBatch {
                    mesh: body.mesh,
                    instances: body.instances.clone(),
                });
            }
            if let Some(w) = weapon.as_ref().filter(|_| !hide_body) {
                main.push(engine::render::SkinnedBatch {
                    mesh: w.mesh,
                    instances: w.instances.clone(),
                });
                if let (Some(av), Some(ww), Some(play_state)) = (
                    render.attachment_view.as_ref(),
                    weapon_world,
                    play.play.as_ref(),
                ) && let Some(def) = play_state
                    .gun
                    .as_ref()
                    .or_else(|| actors.combat.as_ref().and_then(|c| c.weapon_def()))
                {
                    av.draw_batches(
                        &def.id,
                        play_state.equipped_mods(),
                        &play_state.attachments,
                        ww,
                        &mut main,
                        Some(&mut shadow),
                    );
                }
            }
            if let Some(bv) = actors.backpack_view.as_ref() {
                let kind = session.test_backpack.or_else(|| {
                    play.play
                        .as_ref()
                        .and_then(|p| crate::backpack_view::select_backpack(&p.inventory))
                });
                let char_world = Mat4::from_translation(pose.position) * Mat4::from_rotation_y(pose.yaw);
                let bone_base = body.instances[0].bone_base as usize;
                if let Some(pack_batch) =
                    bv.draw_batch(pv, kind, pose.first_person, char_world, &render.bones, bone_base)
                {
                    if !hide_body {
                        main.push(engine::render::SkinnedBatch {
                            mesh: pack_batch.mesh,
                            instances: pack_batch.instances.clone(),
                        });
                    }
                    shadow.push(pack_batch);
                }
            }
        } else if let Some(w) = &weapon
            && let Some(def) = play
                .play
                .as_ref()
                .and_then(|p| p.gun.as_ref())
                .or_else(|| actors.combat.as_ref().and_then(|c| c.weapon_def()))
        {
            // First person: the weapon sits in front of the camera (Godot FirstPersonMount)
            let at = fp_weapon::fp_weapon_matrix_with_physics(
                &render.camera,
                def,
                actors.fp_sway,
                &world.physics,
            );
            main.push(engine::render::SkinnedBatch {
                mesh: w.mesh,
                instances: vec![engine::render::SkinInstance::new(at, 0)],
            });
            if let (Some(av), Some(play_state)) =
                (render.attachment_view.as_ref(), play.play.as_ref())
            {
                av.draw_batches(
                    &def.id,
                    play_state.equipped_mods(),
                    &play_state.attachments,
                    at,
                    &mut main,
                    None,
                );
            }
        }
        shadow.push(body);
        shadow.extend(weapon);
    }
    let people = actors
        .camp_npcs
        .as_ref()
        .map(|c| c.pose(Some(actors.player), &mut render.bones))
        .unwrap_or_default();
    shadow.extend(
        people
            .iter()
            .map(|b| engine::render::SkinnedBatch {
                mesh: b.mesh,
                instances: b.instances.clone(),
            }),
    );
    main.extend(people);
    if let (Some(rv), Some(rescue)) = (actors.rescue_view.as_ref(), play.rescue.as_ref()) {
        let survivors = rv.pose(rescue.active_spots(), actors.player, &mut render.bones);
        shadow.extend(survivors.iter().map(|b| engine::render::SkinnedBatch {
            mesh: b.mesh,
            instances: b.instances.clone(),
        }));
        main.extend(survivors);
    }
    let keepers = actors
        .gunsmith_world
        .pose_shopkeepers(actors.player, &mut render.bones);
    shadow.extend(keepers.iter().map(|b| engine::render::SkinnedBatch {
        mesh: b.mesh,
        instances: b.instances.clone(),
    }));
    main.extend(keepers);
    // R87: wound marks, stumps and flying limb pieces are collected while the zombies are posed.
    let mut gore_draws = crate::zombies::gore_state::GoreDraws::default();
    let zombies = actors
        .zombies
        .as_ref()
        .map(|z| z.pose(render.camera.position, &mut render.bones, &mut gore_draws))
        .unwrap_or_default();
    let mut animals = actors
        .wildlife
        .as_ref()
        .map(|w| w.pose(&mut render.bones))
        .unwrap_or_default();
    animals.extend(
        actors
            .dogs
            .as_ref()
            .map(|d| d.pose(&mut render.bones))
            .unwrap_or_default(),
    );
    animals.extend(
        actors
            .horses
            .as_ref()
            .map(|h| h.pose(&mut render.bones))
            .unwrap_or_default(),
    );
    if let Some(models) = actors.team_models.as_ref() {
        animals.extend(models.pose(&play.team.figures, &mut render.bones));
    }
    shadow.extend(zombies.iter().map(|b| engine::render::SkinnedBatch {
        mesh: b.mesh,
        instances: b.instances.clone(),
    }));
    main.extend(zombies);
    shadow.extend(animals.iter().map(|b| engine::render::SkinnedBatch {
        mesh: b.mesh,
        instances: b.instances.clone(),
    }));
    main.extend(animals);
    campfire::push_campfires(render.campfire_meshes.as_ref(), play, &mut main, &mut shadow);
    crate::lamp_view::push_burning_flames(render.campfire_meshes.as_ref(), &small.burning_cars, &mut main);
    // Car emissives (self-lit lenses) and smoke VFX: non-shadow-casting batches in the main pass
    if !car_draw_states.is_empty() || render.car_smoke.is_active() {
        let markers = render.car_markers;
        let emissives = render.car_emissives.get_or_insert_with(|| crate::car_visuals::CarEmissiveMeshes::new(&gpu.device, &markers));
        emissive::push_car_emissives(emissives, &car_draw_states, &mut render.car_smoke, &mut main);
    }
    if let Some(p) = play.play.as_ref() {
        emissive::push_floodlight_glow(&p.camp.upgrade_view, crate::floodlight_glow::glow_is_night(play.hour), &mut main);
    }
    render.gun_feel.init(&gpu.device);
    render.gun_feel.draw_flash(&mut main);
    render.explosion_view.draw(&gpu.device, &mut main);
    crate::blood_marks::fill_splat_instances(
        render.blood_pool.marks(),
        actors.hit_feel_cfg.blood_fade_sec,
        &mut render.blood_scratch,
    );
    if let Some(batch) = render.blood_splat.build_batch(
        &gpu.device,
        &render.blood_scratch,
        actors.hit_feel_cfg.blood_y_offset_m,
    ) {
        main.push(batch);
    }
    if let Some(batch) = render.hole_fx.batch(&gpu.device) {
        main.push(batch);
    }
    // R88: puddles and footprints on the ground
    if let Some(batch) = render.wet.puddles.batch(&gpu.device) {
        main.push(batch);
    }
    if let Some(batch) = render.wet.footprints.batch(&gpu.device) {
        main.push(batch);
    }
    // R89: char marks of burnt grass
    let char_color = render.wet.fire.char_color();
    if let Some(batch) = crate::app::frame_wet::fire_char_batch(&mut render.wet.fire_char, &render.wet.fire_marks, char_color, &gpu.device) {
        main.push(batch);
    }
    main.extend(render.gore_view.batches(&gpu.device, &gore_draws));
    if let Some(pack) = render.pack.as_ref() {
        render.metro_life.pose(&gpu.device, pack, actors.player, session.time, &mut main);
    }
    let post_params = post::post_params(play, session, &mut lighting);
    #[allow(clippy::let_unit_value)] // a unit value unless the gpu-profiler feature is on
    let mark = engine::gpu_timing::begin(encoder, "world 3D");
    renderer.draw(
        gpu,
        target,
        encoder,
        &render.camera,
        &lighting,
        &items,
        &main,
        &shadow,
        &render.bones,
    );
    engine::gpu_timing::end(encoder, mark);
    let boat_lids = crate::boat_lid::lid_triangles_for_scene(actors.boats.as_ref(), world.world_gen.as_ref().and_then(|g| g.lake()));
    post::draw_sky_water_weather(gpu, target, encoder, &render.camera, &lighting, play.sky.as_ref(), play.subway.underground, &mut play.weather, world, actors.player, session.time, &boat_lids);
    // R85: sparks, smoke, dust and fire after the weather
    render.particle_fx.draw(gpu, target, encoder, &render.camera);
    if let Some(post_pass) = render.post.as_ref() {
        #[allow(clippy::let_unit_value)] // a unit value unless the gpu-profiler feature is on
        let mark = engine::gpu_timing::begin(encoder, "post tonemap");
        post_pass.draw(gpu, target, encoder, &post::with_look(post_params), &render.post_options);
        engine::gpu_timing::end(encoder, mark);
    }
    drop(items);
    crate::props::recycle_batches(main, shadow);
    if let (Some(bench), Some(r)) = (session.bench.as_mut(), render.renderer.as_ref()) {
        bench.step_frame(session.last_dt, &r.last, &mut session.quit);
    }
    render.scratch_beds = beds;
}
