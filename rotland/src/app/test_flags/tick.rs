//! Per-frame dev timers: `--down-at` knock-down and `--hold-e` interaction.

use crate::app::state::{ActorsState, AudioState, PlaySide, RenderState, SessionState, WorldState};
use glam::Vec3;

// new: DECISIONS 2026-12-04 (test only: more damage than any recruit has, so one hit downs them)
const DOWNED_RECRUIT_DAMAGE: f32 = 9999.0;

/// Runs per-frame dev test flags (`--down-at` and `--hold-e`).
pub fn tick_timers(
    session: &mut SessionState,
    render: &mut RenderState,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    audio: &mut AudioState,
) {
    tick_down_at(session, render, actors, play, audio);
    report_horse_runs(session, actors);
    let dt = session.last_dt;
    step_camp_night(session, play, dt);
    tick_downed_recruit(session, world, actors, play);
    tick_pen_run(session, world, actors, play, dt);
    report_camp_night(session);

    if session.test_flags.hold_e && actors.downed.is_down() {
        actors.downed.set_frame_input(true, session.play_time);
    }
}

/// `--down-at`: knocks the player down once the session time reaches it.
fn tick_down_at(
    session: &mut SessionState,
    render: &mut RenderState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    audio: &mut AudioState,
) {
    if let (Some(t), Some(c)) = (session.test_flags.down_at, actors.combat.as_mut())
        && session.time >= t
    {
        session.test_flags.down_at = None;
        let lethal = c.health.current().max(c.health.max()) + 1.0; // new: DECISIONS 2026-11-25
        let ev = c.take_damage_with_downed(
            &[lethal],
            &mut actors.downed.machine,
            session.play_time,
            true,
        );
        if ev.downed_now {
            crate::downed_play::on_knocked_down(
                render,
                play,
                &mut actors.downed,
                c,
                actors.player_visual.as_mut(),
                session.anim_shot.is_pose_frozen(),
                &mut audio.audio,
            );
        } else if ev.died
            && let Some(pv) = actors.player_visual.as_mut()
        {
            pv.animator.play_die();
        }
    }
}

/// The scripted horse runs print their result once and end the session (R51-06b, R51-07, R52-07a).
fn report_horse_runs(session: &mut SessionState, actors: &mut ActorsState) {
    // The scripted `--horse=tame` run prints its result once and ends the session (R51-06b)
    if let Some(h) = actors.horses.as_mut()
        && let Some(run) = h.sim.tame.run.as_mut()
        && run.phase == crate::horse_tame_play::run::RunPhase::Done
        && !run.reported
    {
        run.reported = true;
        for line in run.report() {
            println!("{line}");
        }
        session.quit = true;
    }

    // The scripted `--horse=scare` run prints its result once and ends the session (R51-07)
    if let Some(h) = actors.horses.as_mut()
        && let Some(run) = h.sim.tame.scare.as_mut()
        && run.phase == crate::horse_tame_play::scare_run::ScarePhase::Done
        && !run.reported
    {
        run.reported = true;
        for line in run.report() {
            println!("{line}");
        }
        session.quit = true;
    }

    // The scripted `--horse=ride` run prints its result once and ends the session (R52-07a)
    if let Some(h) = actors.horses.as_mut()
        && let Some(run) = h.ride_run.as_mut()
        && run.is_done()
        && !run.reported
    {
        run.reported = true;
        for line in run.report() {
            println!("{line}");
        }
        session.quit = true;
    }
}

/// Steps and reports the scripted `--camp-night=` run (R58-01, R58-06).
fn step_camp_night(session: &mut SessionState, play: &mut PlaySide, dt: f32) {
    if let (Some(run), Some(play_state)) = (
        session.test_flags.camp_night_run.as_mut(),
        play.play.as_mut(),
    ) {
        let wall_max = play_state.camp.effects().wall_hp_max;
        let wall_hp = play_state.camp.upgrades.wall_hp;
        run.step(
            dt,
            play_state.camp.nights.attack_active(),
            play_state.camp.nights.attackers().len(),
            wall_hp,
            wall_max,
            play_state.camp.nights.traders_open(),
        );
        if run.wants_repair() {
            let before = wall_hp;
            play_state.camp.repair_walls_from_bag(&mut play_state.inventory);
            play_state.hotbar.on_inventory_changed(&play_state.inventory);
            run.note_repair(before, play_state.camp.upgrades.wall_hp);
        }
    }
}

/// `--downed-recruit` (R59-04, R59-09): hires one recruit when the camp has none, then downs the first
/// living one. Waits for this day's morning rollover: it would lift a downed test recruit back up.
fn tick_downed_recruit(
    session: &mut SessionState,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
) {
    if session.test_flags.downed_recruit {
        let morning_done = play.play.as_ref().is_some_and(|p| p.camp.guild.manager().last_refresh_day() == play.clock.day);
        let hired = play.play.as_ref().map_or(0, |p| p.camp.guild.manager().recruits().hired().len());
        if morning_done && hired == 0 {
            super::gear::apply_team(actors, play, 1);
        } else if morning_done
            && let Some(squad) = play.companions.as_mut()
        {
            let mut living = Vec::new();
            squad.targets(&mut living);
            if let Some((id, _)) = living.first().cloned() {
                let mut events = Vec::new();
                squad.damage(&id, DOWNED_RECRUIT_DAMAGE, &mut events);
                let at = squad.draws().find(|d| d.id == id).map(|d| d.position);
                session.test_flags.downed_recruit = false;
                if let Some(at) = at {
                    stand_beside(world, actors, at);
                }
            }
        }
    }
}

/// The scripted `--pen-run=` check: one feed per frame, then it prints its result once and ends (R59-08).
fn tick_pen_run(
    session: &mut SessionState,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    dt: f32,
) {
    if let Some(run) = session.test_flags.pen_run_state.as_mut() {
        super::pen_run_feed::feed(run, dt, world, actors, play);
    }
    if let Some(run) = session.test_flags.pen_run_state.as_mut()
        && run.is_done()
        && !run.reported
    {
        run.reported = true;
        for line in run.report() {
            println!("{line}");
        }
        session.quit = true;
    }
}

/// The scripted `--camp-night=` run prints its result once and ends the session (R58-01). With
/// `--pen-run` too, it prints after the pen run (above, so the pen run has reported first) (R59-08).
fn report_camp_night(session: &mut SessionState) {
    if let Some(run) = session.test_flags.camp_night_run.as_mut()
        && run.is_done()
        && !run.reported
        && session.test_flags.pen_run_state.as_ref().is_none_or(|p| p.is_done())
    {
        run.reported = true;
        for line in run.report() {
            println!("{line}");
        }
        session.quit = true;
    }
}

/// R59-09: moves the player to stand just west of a downed recruit, facing it, so the revive prompt
/// (`recruitReviveReachM`) shows in the picture. Test flag only.
fn stand_beside(world: &WorldState, actors: &mut ActorsState, at: Vec3) {
    // new: DECISIONS 2026-12-04 (test spot: this many metres west of the downed recruit)
    const BESIDE_M: f32 = 1.2;
    let spot = Vec3::new(at.x - BESIDE_M, world.height(at.x - BESIDE_M, at.z), at.z);
    let yaw = crate::app::frame_pens::pen_walk_yaw(at.x - spot.x, at.z - spot.z);
    actors.player = spot;
    if let Some(p) = actors.player_ctrl.as_mut() {
        p.position = spot;
        p.yaw = yaw;
        p.velocity = Vec3::ZERO;
    }
    if let Some(rig) = actors.camera_rig.as_mut() {
        rig.yaw = yaw;
    }
}
