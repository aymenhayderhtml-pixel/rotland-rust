//! HUD for one frame: speech bubbles over camp people, and the play HUD (vitals, compass, vehicle,
//! downed state, water, fishing, siege, team tags, task tracker and the minimap).

use engine::egui;
use glam::Vec3;

use super::super::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};
use crate::{bubbles, hud};

mod vehicle;

/// Speech bubbles over camp people and companions near the player (Godot CampChatBubble + R91).
pub(super) fn speech_bubbles(
    ctx: &egui::Context,
    render: &RenderState,
    actors: &ActorsState,
    companions: Option<&game::guild::companion::CompanionSquad>,
    on_main: bool,
) {
    if on_main {
        return;
    }
    let mut list: Vec<(Vec3, &str, f32)> = Vec::new();
    if let Some(npcs) = actors.camp_npcs.as_ref() {
        let range = npcs.director.data.bubble_range;
        list.extend(
            npcs.director
                .residents()
                .iter()
                .filter(|r| r.visible && r.bubble.is_saying() && r.position.distance(actors.player) < range)
                .map(|r| (r.position + Vec3::Y * 2.0, r.bubble.text.as_str(), r.bubble.alpha())),
        );
    }
    if let Some(squad) = companions {
        list.extend(
            squad
                .active_bubbles()
                .filter(|(pos, _, _)| pos.distance(actors.player) <= 35.0),
        );
    }
    if !list.is_empty() {
        let r = ctx.content_rect();
        bubbles::draw_bubbles(
            ctx,
            render.camera.view_proj(r.width() / r.height().max(1.0)),
            (r.width(), r.height()),
            &list,
        );
    }
}

/// The play HUD: vitals, compass, vehicle, downed state and the world panels over the 3D view.
pub(super) fn hud_panel(
    ctx: &egui::Context,
    render: &RenderState,
    world: &WorldState,
    actors: &ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
    on_main: bool,
) {
    if on_main {
        return;
    }
    // v3.1 T1: the bug note box after F10 (drawn before the HUD state so it always shows)
    if let Some(msg) = crate::bug_snapshot::note::draw(ctx)
        && let Some(ps) = play.play.as_mut()
    {
        ps.show_toast(msg);
    }
    if crate::bug_snapshot::note::is_open() {
        ui.cursor_captured = false;
    }
    let hour = play.hour;
    let day = play.clock.day.max(1) as u32;
    let season = play.seasons.season_name().to_string();
    let Some(mut state) = build_hud_state(ctx, render, world, actors, play, ui, session, hour) else {
        return;
    };
    // V10 W1: the clock label reads the real day and the season next to it.
    state.day = day;
    state.season = Some(season);
    fill_hud_inputs(&mut state, world, actors, play, ui);
    state.hub_open = ui.hub.is_some();
    vehicle::fill_hud_vehicle(&mut state, actors, ui);
    // V10 P3 RF: the reclaim line while inside an overrun town
    crate::reclaim::draw_hud(ctx, play, actors.player);
    draw_hud_and_world(ctx, render, world, actors, play, ui, &mut state, on_main);
    // V3 W1: region line and territory list while the F7 view is on
    if crate::region_play::draw_hud(ctx, &mut play.region_play, &play.rot_adapt, actors) && !ui.screen_open() && !ui.dev_panel.open { ui.cursor_captured = true; }
    // V10 N4: the radial order wheel while the key is held.
    if play.companion_orders.wheel.is_open() {
        rotland_ui::orders_ui::draw_order_wheel(ctx, play.companion_orders.wheel.hovered_slot());
    }
    // V10 P3: the ending screen (queued by the endgame check)
    crate::endgame::wire::draw(ctx, play);
    // V10 P3 RB: the story note page and the final radio choice
    if let Some(ps) = play.play.as_mut() {
        let picked = rotland_ui::story_panel::draw(ctx, ps.main_quest.panel_mut());
        if let Some(picked) = picked
            && let Some(text) = ps.main_quest.choose(&picked)
        {
            ps.show_toast(text);
        }
    }
    draw_train(ctx, world, actors);
}

/// R101: the stop picker, the ride line and a track-block warning.
fn draw_train(ctx: &egui::Context, world: &WorldState, actors: &ActorsState) {
    // V5: the handcar speed and upgrade lines
    crate::handcar::draw_hud(ctx, actors);
    let (Some(train), Some(wgen)) = (actors.train.as_ref(), world.world_gen.as_ref()) else {
        return;
    };
    let picker = train.picker.as_ref().map(|p| hud::train::TrainPickerHud {
        station: wgen
            .rail()
            .stations()
            .get(p.station)
            .map_or_else(String::new, |s| s.name.clone()),
        stops: p
            .options
            .iter()
            .filter_map(|&i| wgen.rail().stations().get(i).map(|s| s.name.clone()))
            .collect(),
    });
    let status = if train.riding() { crate::train_play::ride_line(train, wgen) } else { None };
    let block = crate::train_play::block_line(train).map(str::to_string);
    hud::train::draw_train_hud(ctx, &hud::train::TrainHud { picker, status, block });
}

/// Builds this frame's HUD state from the player and combat stats and refreshes the vitals.
fn build_hud_state(
    ctx: &egui::Context,
    render: &RenderState,
    world: &WorldState,
    actors: &ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
    hour: f32,
) -> Option<hud::HudState> {
    // V10 W6 Z6: the night chase meter, shown only at night.
    let chase_meter = crate::night_chase_play::hud_info(&play.night_chase, hour);
    // V10 C1: armor noise is read before the play state is borrowed mutably below.
    let armor_noise = play.play.as_ref().map_or(0.0, |pl| game::armor_run_noise(&pl.inventory, &pl.armor_cfg));
    let (play_state, p, c) = match (
        play.play.as_mut(),
        actors.player_ctrl.as_ref(),
        actors.combat.as_ref(),
    ) {
        (Some(play_state), Some(p), Some(c)) => (play_state, p, c),
        _ => return None,
    };
    let show_fps = !session.test_flags.no_fps && ui.menus.as_ref().is_none_or(|m| m.settings.show_fps);
    let fps = if show_fps { render.fps } else { 0.0 };
    // An infection lowers the maximum health shown on the HUD.
    let max_health = c.health.max() * play_state.medical.max_health_multiplier(&play_state.medical_cfg);
    let state = play_state.hud(
        c.health.current(),
        max_health,
        p.stamina.current,
        p.stamina.max,
        hour,
        p.yaw,
        fps,
        c.is_dead(),
    );
    let mut state = state;
    state.chase_meter = chase_meter;
    if let Some(wg) = world.world_gen.as_ref() {
        play.region_banner.update(
            session.last_dt,
            || wg.biome_sample(p.position.x, p.position.z),
            |id| wg.biome_registry().get(id).name.clone(),
            || wg.town_at(p.position.x, p.position.z).map(|t| t.name.clone()),
            || wg.metro_name_at(p.position.x, p.position.z).map(str::to_string),
        );
    }
    state.region_banner = play.region_banner.active();
    // V10 C1: the stealth eye with the visibility value and the noise ring
    let sense = crate::stealth_play::sense(
        hour,
        render.flashlight_on,
        actors.player_ctrl.as_ref(),
        world.world_gen.as_deref(),
        armor_noise,
    );
    state.stealth = Some(hud::StealthHudInfo::new(sense.visibility, sense.noise_radius_m));
    let now = ctx.input(|i| i.time);
    let dt = session.last_dt;
    ui.hud.update(dt, now, p.position, p.yaw);
    ui.hud.update_vitals(
        c.health.current(),
        p.stamina.current,
        state.food.map(|(f, _)| f),
        state.water.map(|(w, _)| w),
        dt,
    );
    let picked: Vec<(String, u32)> = std::mem::take(&mut play_state.pending_pickups);
    for (item_id, count) in picked {
        ui.hud.on_pickup(&item_id, count);
        // V10 N5: story notes and tapes (other items return no lines)
        let lines = play_state.main_quest.on_pickup(&item_id, &mut play_state.inventory, &mut play_state.journal);
        for line in lines {
            ui.hud.notify(line, hud::NotificationKind::Info);
        }
        // V10 P3 RB: a finished act marks the next place on the map.
        if let Some(pin) = play_state.main_quest.take_pending_pin()
            && let Some(at) = crate::main_quest::pin_position(world, render.mine.as_ref(), &pin)
        {
            play_state.map_pins.add_pin(at, game::PinColor::Yellow, "Sector 4 story");
        }
    }
    if let Some(overlays) = ui.overlays.as_mut() {
        for notif in overlays.pending_level_ups.drain(..) {
            ui.hud.notify(notif, hud::NotificationKind::Info);
        }
    }
    Some(state)
}

/// Fills the hand, compass, dog, horse and boost parts of the HUD state.
fn fill_hud_inputs(
    state: &mut hud::HudState,
    world: &WorldState,
    actors: &ActorsState,
    play: &mut PlaySide,
    ui: &UiState,
) {
    let (play_state, p, c) = match (
        play.play.as_mut(),
        actors.player_ctrl.as_ref(),
        actors.combat.as_ref(),
    ) {
        (Some(play_state), Some(p), Some(c)) => (play_state, p, c),
        _ => return,
    };
    // R10-04 inputs: what is in the hand, the scope, the camp / waypoint on the compass, the dog
    state.held = if play_state.gun.is_some() {
        hud::HeldKind::Gun
    } else if c.weapon_id().is_some() {
        hud::HeldKind::Melee
    } else {
        hud::HeldKind::None
    };
    state.scoped = ui.cursor_captured
        && ui.right_held
        && play_state.gun.as_ref().is_some_and(|g| g.scope.is_some());
    let at = p.position;
    if let Some(g) = world.world_gen.as_ref() {
        let safe_bonus = play_state.camp.effects().safe_zone_half_bonus;
        state.in_safe_zone = g.settlements().iter().any(|s| s.contains(at, safe_bonus, g.config()));
        if let Some(s) = g.settlements().first() {
            let dist = glam::Vec2::new(s.center.x - at.x, s.center.z - at.z).length();
            state.camp = Some(hud::CampHudInfo::new(
                game::hud_math::relative_angle_deg(at.x, at.z, s.center.x, s.center.z, p.yaw),
                dist,
            ));
        }
    }
    if let Some(wp) = play_state.map.waypoint {
        let dist = glam::Vec2::new(wp.x - at.x, wp.y - at.z).length();
        state.waypoint = Some(hud::WaypointHudInfo::new(
            game::hud_math::relative_angle_deg(at.x, at.z, wp.x, wp.y, p.yaw),
            dist,
        ));
    }
    state.pins = play_state
        .map_pins
        .pins
        .iter()
        .map(|pin| {
            let dist = glam::Vec2::new(pin.position.x - at.x, pin.position.y - at.z).length();
            hud::CompassPinHudInfo::new(
                game::hud_math::relative_angle_deg(at.x, at.z, pin.position.x, pin.position.y, p.yaw),
                dist,
                pin.color.rgb(),
                pin.label.clone(),
            )
        })
        .collect();
    // V10 N4: a Tracker dog marks nearby zombies on the compass.
    if let Some(dog) = actors
        .dogs
        .as_ref()
        .and_then(|d| d.sim.dog())
        .filter(|d| !d.is_dead())
        && let Some(radius) = dog.specialty().tracker_radius_m(crate::companion_orders::config())
    {
        for (_, zpos) in game::orders::tracker_marks(at, &actors.zombie_status_scratch, radius, 5) {
            let dist = glam::Vec2::new(zpos.x - at.x, zpos.z - at.z).length();
            state.pins.push(hud::CompassPinHudInfo::new(
                game::hud_math::relative_angle_deg(at.x, at.z, zpos.x, zpos.z, p.yaw),
                dist,
                [214, 64, 64],
                "Zombie".to_string(),
            ));
        }
    }
    if let Some(d) = actors.dogs.as_ref().and_then(|d| d.sim.dog()).filter(|d| !d.is_dead()) {
        state.dog = Some(
            hud::DogHudInfo::new(d.name().to_string(), d.health().current(), d.health().max())
                .with_training(d.level(), d.specialty().label()),
        );
    }
    // Wild horse trust bar and the tamed horse strip (R51-06b)
    if let Some(h) = actors.horses.as_ref() {
        state.horse_trust = crate::horse_tame_play::prompt::trust_bar(&h.sim, p.position).map(|t| hud::horse::HorseTrustHudInfo {
            trust: t.trust,
            feeds: t.feeds,
            feeds_needed: t.feeds_needed,
        });
        state.tamed_horse = h.sim.tamed.as_ref().map(|t| hud::horse::TamedHorseHudInfo {
            name: t.name.clone(),
            mode: t.mode.label().to_string(),
            health: crate::horse_tame_play::prompt::health_text(&h.sim),
        });
    }
    let max_charge = play_state.boosts_cfg.night_vision.max_charge.max(1.0);
    // V10 S3: the active meal buff pills, oldest first.
    let mut meals: [Option<hud::MealHud>; hud::MEAL_PILLS] = [None; hud::MEAL_PILLS];
    for (slot, meal) in meals.iter_mut().zip(play_state.nutrition.meals()) {
        *slot = Some(hud::MealHud { buff: meal.buff, seconds: meal.seconds_left });
    }
    state.boosts = Some(hud::BoostsHudInfo {
        heal_seconds: play_state.boosts.heal_seconds_remaining(),
        adrenaline_seconds: play_state.boosts.free_sprint_seconds_remaining(),
        nvg_on: play_state.night_vision.on,
        nvg_charge_frac: (play_state.night_vision.charge / max_charge).clamp(0.0, 1.0),
        meals,
    });
    // V10 S1: active medical conditions as small chips above the health bar.
    let mut chips: Vec<hud::ConditionChip> = play_state
        .medical
        .active(&play_state.medical_cfg)
        .into_iter()
        .map(|c| hud::ConditionChip::new(c.kind.short(), c.severity, c.kind.color()))
        .collect();
    // V10 W5 S6: the gas mask filter left, or the badlands toxic air warning.
    if play_state.hygiene.mask_worn() {
        let frac = play_state.hygiene.filter_frac();
        chips.push(hud::ConditionChip::new(
            if frac > 0.0 {
                format!("MASK {:.0}%", frac * 100.0)
            } else {
                "MASK EMPTY".to_string()
            },
            frac,
            if frac > 0.2 { [150, 190, 120] } else { [210, 150, 60] },
        ));
    } else if play_state.hygiene.toxic_rate() > 0.0 {
        chips.push(hud::ConditionChip::new("TOXIC", 0.6, [200, 90, 200]));
    }
    state.medical = (!chips.is_empty()).then(|| hud::MedicalHudInfo::new(chips));

    // V10 S4: comfort at camp and the Rested buff timer.
    if let Some(cfg) = crate::comfort_play::config() {
        let comfort = &play.comfort;
        if state.in_safe_zone || comfort.score() > 0 || comfort.is_rested() {
            state.comfort = Some(hud::ComfortHudInfo {
                score: comfort.score(),
                max_score: cfg.max_score,
                rest_fraction: comfort.rest_fraction(cfg),
                buff_seconds: comfort.buff_seconds(),
                buff_total_seconds: cfg.buff.minutes * 60.0,
            });
        }
    }

    // V10 S5: the carry weight line while the bag is over the limit.
    state.weight = crate::weight_play::hud_info(play_state);
}

/// True when the play-side guard (play state, player and combat) is not all present.
fn play_guard_missing(actors: &ActorsState) -> bool {
    actors.player_ctrl.is_none() || actors.combat.is_none()
}

/// Draws the HUD and the world panels over the 3D view.
fn draw_hud_and_world(
    ctx: &egui::Context,
    render: &RenderState,
    world: &WorldState,
    actors: &ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    hud_state: &mut hud::HudState,
    on_main: bool,
) {
    if play.play.is_none() || play_guard_missing(actors) {
        return;
    }
    let Some(play_state) = play.play.as_mut() else {
        return;
    };
    let Some(c) = actors.combat.as_ref() else {
        return;
    };
    ui.hud.populate_state(hud_state);
    hud_state.mega_herd_warning = play_state.mega_herds.hud_banner().map(str::to_string);
    hud_state.world_event = play_state.world_events.banner();
    hud_state.downed = crate::downed_play::hud_info(&actors.downed, play_state);
    hud_state.warmth = play.temperature.as_ref().map(|t| t.hud_info(t.hud_tier));
    hud::draw_hud(ctx, hud_state, &mut ui.icons);
    if !c.is_dead() {
        crate::swim_view::draw_water_warning(ctx, play.water.warning, play.water.stamina_fraction);
        if play.water.fishing.machine().phase == game::FishingPhase::Idle && play.water.has_rod && play.water.can_fish {
            crate::fishing_view::draw_fishing_hint(ctx);
        }
        crate::fishing_view::draw_fishing_bar(ctx, play.water.fishing.machine());
        if let Some(siege) = play.siege.as_ref() {
            crate::siege_view::draw_base_alert(ctx, siege.alert_fraction());
        }
        let mut night_bottom = None;
        let pre_hint = play_state.camp.nights.pre_siege_hint();
        if let Some(h) = play_state.camp.nights.hud() {
            night_bottom = crate::camp_night_view::draw_camp_night_panel(
                ctx,
                &h.text,
                h.wall_fraction,
                h.danger,
                pre_hint.as_deref(),
            );
        } else if let Some(h) = pre_hint.as_deref() {
            night_bottom = crate::camp_night_view::draw_camp_night_panel(ctx, "", None, false, Some(h));
        }
        if !super::super::frame_siege::menu_open(ui) && !on_main
            && let Some((name, fraction)) = super::super::frame_siege::aimed_damaged_part(&play.build_mode.base, &play.build_mode.config, &render.camera)
        {
            crate::siege_view::draw_part_health(ctx, &name, fraction);
        }
        // R84 F1 view: object health list (off by default)
        if ui.dev_panel.object_health && !super::super::frame_siege::menu_open(ui) {
            crate::breach_view::draw_object_health(
                ctx,
                &play.build_mode.base,
                &play.build_mode.config,
                play.breach.cfg.as_ref(),
                actors.player,
            );
        }
        // Hired teammates: party panel and name tags (R23-N5)
        let aspect = {
            let r = ctx.content_rect();
            r.width() / r.height().max(1.0)
        };
        super::super::frame_team::draw_hud(ctx, &play.team.figures, render.camera.view_proj(aspect), actors.player);
        // Guild task tracker under the clock (R24-N6); hidden behind menus, camp screens and the hub
        if !super::super::frame_siege::menu_open(ui)
            && !on_main
            && ui.camp_ui.is_none()
            && ui.hub.is_none()
            && ui.gunsmith.is_none()
            && ui.mine_shop.is_none()
        {
            crate::guild_task_view::draw_task_tracker(ctx, &play.guild_panel.rows, play.guild_panel.max_rows, night_bottom);
        }
    }
    super::super::minimap::draw_minimap_hud(ctx, world, actors, play_state, ui);
    // V10 Z4: boss health bar at the top while a boss is near.
    crate::bosses::draw::draw(ctx, world, actors.zombies.as_ref(), actors.player);
    if let (Some(t), false) = (&play.hint_text, c.is_dead()) {
        hud::hint::draw_hint(ctx, t);
    }
}
