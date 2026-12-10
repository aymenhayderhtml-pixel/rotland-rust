//! The per-frame trap step (V10 W5 B3): trigger the traps near the player, apply their hits,
//! light and noise, reload turrets and keep spent traps out of the list.

use game::traps::{TrapEvent, TrapTarget};
use glam::Vec3;

use crate::app::state::{ActorsState, PlaySide};

/// Steps the traps. Wired in `app/frame_sim.rs`.
pub fn step(dt: f32, actors: &mut ActorsState, play: &mut PlaySide) {
    let Some(cfg) = play.traps.config().cloned() else {
        play.traps.lights.clear();
        return;
    };
    let Some(check_dt) = play.traps.check_delay(dt, cfg.check_every_s) else {
        return;
    };
    // Lights last until the next check, so a burning flare does not flicker between checks.
    play.traps.lights.clear();
    if play.traps.traps.is_empty() {
        return;
    }
    let Some(z) = actors.zombies.as_mut() else {
        return;
    };
    let player = actors.player;
    // Only zombies near the player are fed to the traps: the rest cost nothing.
    let targets: Vec<TrapTarget> = z
        .list
        .iter()
        .filter(|q| !q.health.is_dead() && q.position.distance(player) <= cfg.active_range_m)
        .map(|q| TrapTarget {
            id: q.id,
            position: q.position,
        })
        .collect();
    // The turret runs off the base grid: power being made this frame or charge in the battery.
    let powered = play.power.frame.input_w > 0.0 || play.power.state.battery > 0.0;
    let events = play.traps.traps.tick(&cfg, check_dt, &targets, powered);
    for event in events {
        match event {
            TrapEvent::Hit {
                zombie,
                damage,
                slow_seconds,
                ..
            } => {
                if damage > 0.0 {
                    z.hit_unclaimed(zombie, game::DamageInfo::new(damage), Vec3::ZERO);
                }
                if slow_seconds > 0.0
                    && let Some(q) = z
                        .list
                        .iter_mut()
                        .find(|q| q.id == zombie && !q.health.is_dead())
                {
                    q.brain.stagger_for(slow_seconds);
                }
            }
            TrapEvent::Shot {
                zombie,
                damage,
                power,
                ..
            } => {
                z.hit_unclaimed(zombie, game::DamageInfo::new(damage), Vec3::ZERO);
                play.power.state.battery = (play.power.state.battery - power).max(0.0);
            }
            TrapEvent::Flare {
                position,
                noise_radius,
                light_radius,
                ..
            } => {
                if noise_radius > 0.0 {
                    for q in z.list.iter_mut().filter(|q| {
                        !q.health.is_dead() && q.position.distance(position) <= noise_radius
                    }) {
                        q.brain.alert_chase(position);
                    }
                }
                if light_radius > 0.0 {
                    play.traps.lights.push(flare_light(position, light_radius));
                }
            }
        }
    }
    if let Some(play_state) = play.play.as_mut() {
        play.traps.reload_near(player, &mut play_state.inventory);
    }
}

/// A warm downward light for a burning flare.
fn flare_light(position: Vec3, range: f32) -> engine::render::SpotLight {
    engine::render::SpotLight {
        position: position + Vec3::Y * 0.6,
        direction: Vec3::NEG_Y,
        range,
        angle_deg: 180.0, // omni: the small-light shader treats 180 degrees as a point light
        color: Vec3::new(1.0, 0.35, 0.18),
        energy: 1.4,
    }
}
