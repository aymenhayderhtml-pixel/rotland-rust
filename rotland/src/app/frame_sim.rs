//! Simulation updates: zombie AI, camp guards, wildlife, companion dogs, and bite damage.

use glam::Vec3;

use super::frame_boats::step_boats;
use super::frame_sim_player::step_water;
use super::state::{ActorsState, AudioState, PlaySide, RenderState, SessionState, UiState, WorldState};

mod actors;
mod input;

fn update_blood_marks(
    dt: f32,
    render: &mut RenderState,
    world: &WorldState,
    actors: &mut ActorsState,
) {
    render.blood_pool.update(dt);
    let Some(z) = actors.zombies.as_mut() else {
        return;
    };
    let cfg = &actors.hit_feel_cfg;
    for (idx, (pos, died_now)) in z.take_blood_events().into_iter().enumerate() {
        let (point, normal) = world
            .physics
            .raycast(pos + Vec3::Y * 0.8, Vec3::NEG_Y, 2.5)
            .map_or((pos, Vec3::Y), |h| (h.point, h.normal));
        let seed = pos.x * 12.9898
            + pos.z * 78.233
            + (idx + render.blood_pool.marks().len()) as f32 * 1.618;
        let yaw = seed.rem_euclid(std::f32::consts::TAU);
        let radius = if died_now {
            cfg.blood_kill_radius_m
        } else {
            cfg.blood_hit_radius_m
        };
        render
            .blood_pool
            .spawn(point, normal, yaw, radius, cfg.blood_lifetime_sec);
    }
}

/// Executes entity AI simulations: zombies, POI spawns, voices, guards, wildlife, cars, and dogs.
#[allow(clippy::too_many_arguments)]
pub fn update_sim(
    dt: f32,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
    audio: &mut AudioState,
) {
    if session.test_flags.crash_test {
        panic!("--crash-test: forced crash for the R70 checks");
    }
    // V10 W6: a new game day shows the "World age" line
    if let (Some(line), Some(state)) = (play.world_aging.tick(play.clock.day), play.play.as_mut()) {
        state.show_toast(line);
        // V10 P3 RE: the world age is also kept as a journal page.
        let _ = state.journal.unlock(game::journal::JournalCategory::Notes, "world_age");
    }
    if let Some(state) = play.play.as_mut() {
        state.set_fresh_food_chance(play.world_aging.fresh_food(1.0));
    }
    let _phase = engine::timing::PhaseScope::new("physics");
    {
        let _phase = engine::timing::PhaseScope::new("blood/gore");
        update_blood_marks(dt, render, world, actors);
        super::frame_gore::update_gore(render, actors);
    }
    let alive = !actors.combat.as_ref().is_some_and(|c| c.is_dead());
    if !actors.hit_pause.is_paused() {
        let mut noises_scratch = std::mem::take(&mut actors.noises_scratch);
        noises_scratch.clear();
        input::collect_noises(actors, &mut noises_scratch);
        input::prime_horse_noises(actors, &noises_scratch);

        let player_unreachable = actors.climb.is_active();
        let player_in_safe_zone = input::player_safe_zone(world, actors, play);
        // V10 W6 C4: smoke hides the player from the zombies while it covers them.
        let smoke_sight = play.play.as_ref().map_or(1.0, |p| p.gadgets.sight_factor());

        if let Some(z) = actors.zombies.as_mut() {
            let (hit_from, big_knock, mut bites) = {
                let _phase = engine::timing::PhaseScope::new("zombie core");
                input::step_zombie_core(
                    dt,
                    alive,
                    z,
                    actors.player,
                    &mut actors.combat,
                    actors.player_ctrl.as_mut(),
                    actors.player_visual.as_mut(),
                    &mut actors.guard,
                    &mut actors.heard_scratch,
                    &mut actors.scream_noises,
                    actors.horses.as_mut(),
                    &actors.riding,
                    &mut actors.noise_rings,
                    world,
                    play,
                    ui,
                    session,
                    audio,
                    &noises_scratch,
                    &mut actors.bites_scratch,
                    &mut actors.toxic_clouds,
                    &mut actors.downed,
                    render,
                    player_unreachable,
                    player_in_safe_zone,
                    smoke_sight,
                    &mut actors.shield,
                )
            };

            let zombie_status = {
                let _phase = engine::timing::PhaseScope::new("poi/voices/guards");
                actors::step_poi_voices_guards(dt, actors, world, render, play, audio)
            };
            {
                let _phase = engine::timing::PhaseScope::new("wildlife+spawn");
                actors::step_wildlife_and_spawn(
                    dt,
                    alive,
                    actors,
                    world,
                    play,
                    ui,
                    audio,
                    &noises_scratch,
                    &zombie_status,
                    &mut bites,
                );
            }
            {
                let _phase = engine::timing::PhaseScope::new("cars");
                actors::step_cars(dt, actors, world, play, audio);
            }
            {
                let _phase = engine::timing::PhaseScope::new("sim rest");
                actors::step_siege_buildings_nav(dt, alive, actors, world, render, play);
                actors::step_dogs(dt, alive, actors, world, play, session, audio, &zombie_status);
                actors::step_team_and_doors(dt, actors, world, render, play, ui);
                actors::step_guild_and_metro(
                    dt,
                    actors,
                    world,
                    render,
                    play,
                    ui,
                    &noises_scratch,
                    &zombie_status,
                );
            }

            actors.zombie_status_scratch = zombie_status;
            actors.noises_scratch = noises_scratch;

            {
                let _phase = engine::timing::PhaseScope::new("bites");
                input::apply_bites(actors, render, play, session, audio, &bites, hit_from, big_knock);
            }
            actors.bites_scratch = bites;
        }
    }
    // Exhaust and damage smoke ticks once per frame whenever cars exist (independent of the zombie sim)
    if let Some(cars) = actors.cars.as_ref() {
        let _phase = engine::timing::PhaseScope::new("car smoke");
        let draw_states = cars.draw_states();
        render.car_smoke.update(dt, &draw_states, &render.car_markers);
    }
    {
        let _phase = engine::timing::PhaseScope::new("explosions");
        render.explosion_view.update(dt, actors.player);
    }

    // R59-05: camp pens (animals go in on a night attack, heal there, come out after)
    {
        let _phase = engine::timing::PhaseScope::new("pens");
        super::frame_pens::update(dt, world, actors, play);
    }
    // V10 W4 Z3: plague nests (ambient zombies, daily town threat, map marker, destroyed loot)
    {
        let _phase = engine::timing::PhaseScope::new("nests");
        crate::nests::step(dt, world, actors, play);
    }
    // V10 W5 W7: radio towers (placement, leg colliders, climbed map reveal and marker)
    {
        let _phase = engine::timing::PhaseScope::new("towers");
        crate::towers::step(world, play);
    }
    // V10 N6: town reclaim (kills in an overrun town, freeing it, supply drops, map markers)
    crate::reclaim::step(world, actors, play);
    // V10 P3: victory paths (checked once per game hour; shows endings)
    crate::endgame::wire::step(play, world);
    // V10 QA: boss zombies (spawn at their place, health sync, death rewards)
    if let Some(z) = actors.zombies.as_mut() {
        let _phase = engine::timing::PhaseScope::new("bosses");
        crate::bosses::step::step(
            z,
            world,
            render,
            play,
            actors.combat.as_mut(),
            &mut actors.downed,
            session.play_time,
            actors.player,
            dt,
        );
    }
    // V10 Z7: livestock (pen feed and products, wire snares)
    {
        let _phase = engine::timing::PhaseScope::new("livestock");
        crate::livestock::step(play);
    }
    // V10 W5 B3: traps (trigger, wear, flare light, turret shots and reload near the player)
    {
        let _phase = engine::timing::PhaseScope::new("traps");
        crate::traps::step(dt, actors, play);
    }
    {
        let _phase = engine::timing::PhaseScope::new("horses");
        super::frame_horses::step_horses(dt, render, play, actors, world);
    }
    // V10 W5 V4: the pulled hand cart follows the player, a hitched trailer follows its car
    {
        let _phase = engine::timing::PhaseScope::new("carts");
        crate::carts::step(dt, world, actors);
    }
    {
        let _phase = engine::timing::PhaseScope::new("boats");
        step_boats(dt, world, actors);
    }
    {
        let _phase = engine::timing::PhaseScope::new("water");
        step_water(dt, alive, world, actors, play, session, audio);
    }
    // V10 P6: the auto journal records what the player sees and does
    {
        let _phase = engine::timing::PhaseScope::new("journal");
        crate::journal_play::update(world, actors, play);
    }
}
