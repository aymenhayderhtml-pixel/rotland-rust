//! Camp progression, profile stats, skill overlays and map/farm updates.

use super::super::state::{ActorsState, AudioState, PlaySide, SessionState, UiState, WorldState};
use crate::hub_ui;

pub(super) fn update_profile_stats(
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    audio: &mut AudioState,
    night: bool,
) {
    if let (Some(play_state), Some(z)) = (play.play.as_mut(), actors.zombies.as_mut()) {
        // Profile numbers: deaths, distance travelled (teleports skipped), kills and headshots
        let dead_now = actors.combat.as_ref().is_some_and(|c| c.is_dead());
        if dead_now && !actors.was_dead {
            play_state.stats.record_death();
        }
        actors.was_dead = dead_now;
        if !dead_now {
            play_state.stats.update_position(glam::Vec2::new(actors.player.x, actors.player.z));
        }
        play_state.stats.record_day(play.clock.day);
        for (kind, headshot) in z.take_kills() {
            let base_xp = z.xp_for_kind(&kind);
            play_state.stats.record_kill(&kind, headshot);
            let in_city = world.world_gen.as_ref().and_then(|g| g.city()).is_some_and(|c| c.contains(glam::Vec2::new(actors.player.x, actors.player.z)));
            play_state.camp.on_zombie_killed(&kind, night, in_city);
            play.reclaim.note_kill(); // V10 N6: counts toward freeing an overrun town
            play_state.camp.award_combat_kill_xp(base_xp, headshot);
            if let Some(a) = audio.audio.as_mut() {
                a.event("zombieDeath", Some(actors.player));
            }
        }
        let stealth_kills = z.take_stealth_kills();
        if stealth_kills > 0 {
            let xp = play_state.camp.skills.perks().xp_rewards().stealth_kill * (stealth_kills as f32);
            play_state.camp.skills.add_xp("stealth", xp);
        }
        // V3 W4: every kill teaches the Rot in that territory how the player fights.
        for (id, at, method) in z.take_adapt_kills() {
            z.adapt.remove(&id);
            play.rot_adapt.forget(id);
            let territory = crate::rot_adapt_play::territory_at(&play.region_play, at);
            if let Some(line) = play.rot_adapt.record_kill(&play.region_play, &territory, method) {
                play_state.show_toast(line);
            }
        }
    }
}

pub(super) fn update_camp_progress(
    dt: f32,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
) {
    // V3 W1: one region turn per passed game day, events shown as HUD notices
    play.region_play.advance(play.clock.day, |line| {
        ui.hud.notify(line, crate::hud::NotificationKind::Info);
    });
    if let (Some(play_state), Some(z)) = (play.play.as_mut(), actors.zombies.as_mut()) {
        // V10 W6 W5: curveball world events (start/end by day, HUD banner and message line).
        let changes = play_state.world_events.step(dt, play.clock.day);
        let player_xz = glam::Vec2::new(actors.player.x, actors.player.z);
        for change in changes {
            match change {
                game::world_events::EventChange::Started(ev) => {
                    ui.hud.notify(
                        format!("{}: {}", ev.title, ev.journal_text),
                        crate::hud::NotificationKind::Warning,
                    );
                    if ev.effects.mega_herd_extra > 0 {
                        crate::world_events::lure_mega_herd(
                            &mut play_state.mega_herds,
                            player_xz,
                            ev.effects.mega_herd_extra,
                        );
                    }
                }
                game::world_events::EventChange::Ended(title) => {
                    ui.hud.notify(format!("{title} has passed"), crate::hud::NotificationKind::Info);
                }
            }
        }
        // V10 N7 / P3 RF: roadside events (distance on road rolls one event at a time)
        let road_hits = play_state.road_events.step(actors.player, world.world_gen.as_deref());
        for hit in &road_hits {
            let forward = actors
                .player_ctrl
                .as_ref()
                .map_or(glam::Vec3::NEG_Z, |p| glam::Vec3::new(-p.yaw.sin(), 0.0, -p.yaw.cos()));
            let spawn_ahead = play_state.road_events.spawn_ahead_m();
            let (line, action) =
                crate::road_events::play::plan_hit(hit, actors.player, forward, spawn_ahead);
            let ground = |wx: f32, wz: f32| world.physics.ground_height(wx, wz);
            match action {
                crate::road_events::play::HitAction::None => {}
                crate::road_events::play::HitAction::Loot { at, drops } => {
                    let y = ground(at.x, at.z).unwrap_or(at.y);
                    for (item, count) in &drops {
                        play_state
                            .world_items
                            .add(item.clone(), *count, glam::Vec3::new(at.x, y + 0.1, at.z));
                    }
                }
                crate::road_events::play::HitAction::Zombies { at, kind, count } => {
                    let y = |x: f32, z: f32| ground(x, z).unwrap_or(at.y);
                    crate::road_events::play::spawn_zombies(z, &kind, count, at, actors.player, &y);
                }
                crate::road_events::play::HitAction::Dog { at, lot } => {
                    if let Some(dogs) = actors.dogs.as_mut() {
                        let y = ground(at.x, at.z).unwrap_or(at.y);
                        dogs.sim.spawn_stray_at(&lot, glam::Vec3::new(at.x, y, at.z));
                    }
                }
                crate::road_events::play::HitAction::Raiders { at, count } => {
                    if play.raiders.is_none() {
                        let seed = world.world_gen.as_ref().map_or(0, |w| w.seed()) as u64;
                        play.raiders = game::raiders::Raiders::from_repo(seed).ok();
                    }
                    if let Some(r) = play.raiders.as_mut() {
                        let n = r.spawn_ambush(at, count as usize, &ground);
                        ui.hud.notify(
                            format!("Raiders ambush: {n} appear"),
                            crate::hud::NotificationKind::Warning,
                        );
                    }
                }
                crate::road_events::play::HitAction::Survivor { at, food, faction, rep, drops } => {
                    let y = ground(at.x, at.z).unwrap_or(at.y);
                    play_state
                        .road_events
                        .queue_survivor(glam::Vec3::new(at.x, y, at.z), food, faction, rep, drops);
                }
            }
            ui.hud.notify(line, crate::hud::NotificationKind::Info);
        }
        // V10 W6 W5: the running event's shop effects (trader boom, fuel drought).
        let event_fx = play_state.world_events.effects();
        play_state
            .camp
            .trader
            .set_event_pricing(event_fx.trader_price_mult, event_fx.fuel_price_mult);
        play_state
            .camp
            .trader
            .set_event_restock_mult(event_fx.trader_stock_mult);
        let morning = play_state.camp.tick(play.clock.day, play.hour);
        if morning {
            // V3 W4: the Rot forgets a little each day.
            play.rot_adapt.day_passed();
        }
        crate::region_play::link::sync_frame(
            &mut play.region_play,
            play_state,
            actors,
            ui,
            morning,
            play.clock.day,
            play.hour,
        );
        // V10-W3 B5: workstation runtimes follow the station parts placed in the base
        play_state.camp.workstations.sync_from_base(&play.build_mode.base);
        // Living world (R95): caravan and overrun news goes to the HUD message line (its own timer)
        if let Some(note) = play_state.camp.living_note.take() {
            ui.hud.notify(note, crate::hud::NotificationKind::Info);
        }
        // Radio Distress: dawn offers, and rescued calls drop out with a notice (R60-06)
        let radio_notices = crate::distress_play::sync(&mut play_state.camp, play.rescue.as_ref(), morning, play.clock.day);
        for line in radio_notices {
            ui.hud.notify(line, crate::hud::NotificationKind::Info);
        }
        if session.test_flags.job_demo {
            crate::app::test_flags::job_apply::apply_job_demo(&mut play_state.camp);
        }
        if morning {
            // Downed teammates get back up at camp (R23-N5)
            let camp = super::super::frame_team::camp_point(world.world_gen.as_deref());
            super::super::frame_team::on_morning(&mut play.companions, &mut play.team, camp, &mut ui.hud);
        }
        if let Some((line, lvl)) = play_state.camp.tick_upgrades(play.elapsed_hours) {
            let name = play_state.camp.upgrade_name(line, lvl);
            ui.hud.notify(format!("Upgrade finished: {name}"), crate::hud::NotificationKind::Info);
        }
        if let Some(g) = actors.camp_guards.as_mut() {
            let eff = play_state.camp.effects();
            g.config.guard_damage = eff.guard_damage;
            g.config.guard_range = eff.guard_range;
            g.config.guard_fire_interval = eff.guard_fire_interval;
        }
        // Tower guards follow the guards level (R57-05); a loaded save applies on its first frame
        let guards_level = play_state.camp.levels().guards;
        if let Some((layout, cfg)) = play_state.camp.upgrade_view.guard_inputs() {
            super::super::frame_camp_guards::sync_tower_guards(actors.camp_npcs.as_mut(), guards_level, layout, cfg);
        }
    }
}

pub(super) fn update_skill_overlays(
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    dt: f32,
) {
    if let (Some(play_state), Some(_z)) = (play.play.as_mut(), actors.zombies.as_mut()) {
        // XP gains show as toasts, level-ups as a banner (Godot XpToastStack / LevelUpBanner)
        let overlays = ui
            .overlays
            .get_or_insert_with(|| hub_ui::HubUiState::new(hub_ui::HubScreen::Tab(hub_ui::HubTab::Bag)));
        let first = play.skill_seen.is_empty();
        for def in play_state.camp.skills.registry().all() {
            let now = (
                play_state.camp.skills.get_level(&def.id),
                play_state.camp.skills.get_xp(&def.id),
            );
            let before = if let Some(entry) = play.skill_seen.get_mut(&def.id) {
                let prev = *entry;
                *entry = now;
                Some(prev)
            } else {
                play.skill_seen.insert(def.id.clone(), now);
                None
            };
            if let (false, Some((level, xp))) = (first, before) {
                if now.0 > level {
                    overlays.trigger_level_up(&def.name, now.0);
                    overlays.add_xp_toast(&def.id, &def.name, now.1.max(1.0));
                } else if now.1 > xp + 0.01 {
                    overlays.add_xp_toast(&def.id, &def.name, now.1 - xp);
                }
            }
        }
        overlays.update_overlays(dt);
    }
}

pub(super) fn update_map_and_farm(play: &mut PlaySide, actors: &mut ActorsState) {
    // V10 W1: the season speeds up or stops crop growth (winter = 0).
    let season_growth = play.seasons.crop_growth();
    if let (Some(play_state), Some(z)) = (play.play.as_mut(), actors.zombies.as_mut()) {
        // The map fills in around the player
        play_state.map.reveal(glam::Vec2::new(actors.player.x, actors.player.z));

        // Crops grow with the clock; zombies walking over field beds can trample them
        let camp = &mut play_state.camp;
        camp.farm.sync_clock_season(&play.clock, Some(&camp.skills), season_growth);
        if camp.farm.has_vulnerable_crops()
            && !camp
                .farm
                .trample_step(z.active().into_iter().map(|a| (a.id, a.position)))
                .is_empty()
        {
            play_state.show_toast("A zombie trampled a crop".into());
        }
    }
}
