//! Audio updates: listener positioning, volume settings, day/night ambient loops, and footsteps.

use super::state::{ActorsState, AudioState, PlaySide, RenderState, UiState};

// godot: Audio/Footsteps.cs:11
const WALK_STEP_INTERVAL_S: f32 = 0.5;
// godot: Audio/Footsteps.cs:12
const SPRINT_STEP_INTERVAL_S: f32 = 0.33;
// godot: Audio/Footsteps.cs:13
const MIN_STEP_SPEED_MPS: f32 = 0.5;

fn footstep_interval(is_sprinting: bool) -> f32 {
    if is_sprinting {
        SPRINT_STEP_INTERVAL_S
    } else {
        WALK_STEP_INTERVAL_S
    }
}

fn is_night(hour: f32) -> bool {
    // Reuses the single source of truth for day/night hours (20:00..06:00).
    game::camp_nights::is_night_hour(hour)
}

pub fn footsteps_tick(
    dt: f32,
    audio: &mut audio::Audio,
    step_timer: &mut f32,
    player_ctrl: &game::Player,
    alive: bool,
) {
    *step_timer -= dt;
    if player_ctrl.on_floor && player_ctrl.horizontal_speed() >= MIN_STEP_SPEED_MPS && alive {
        if *step_timer <= 0.0 {
            audio.play_ui("footstep_grass");
            *step_timer = footstep_interval(player_ctrl.is_sprinting);
        }
    } else {
        *step_timer = 0.0;
    }
}

/// Updates 3D audio listener, volume levels from settings, day/night sound loops, and footstep audio.
pub fn update_audio(
    dt: f32,
    render: &RenderState,
    actors: &ActorsState,
    play: &PlaySide,
    ui: &UiState,
    audio: &mut AudioState,
) {
    let alive = !actors.combat.as_ref().is_some_and(|c| c.is_dead());
    if let Some(a) = audio.audio.as_mut() {
        a.set_listener(render.camera.position, render.camera.forward());
        if let Some(m) = &ui.menus {
            a.set_volumes(
                m.settings.master_volume,
                m.settings.music_volume,
                m.settings.sfx_volume,
            );
        }
        a.tick(dt, is_night(play.hour));
        if let Some(p) = actors.player_ctrl.as_ref() {
            footsteps_tick(dt, a, &mut audio.step_timer, p, alive);
        }
        // Continuous RPM-pitched engine loop while the 4x4 is driven (silent when dead / paused)
        let paused = ui.menus.as_ref().is_some_and(|m| m.is_open());
        let (engine_on, rpm) = match (alive, paused, actors.riding.car_id().and(actors.cars.as_ref()).and_then(|c| c.driven_car())) {
            (true, false, Some(car)) => (
                car.is_engine_on(),
                car.engine_rpm.clamp(0.0, 1.0),
            ),
            _ => (false, 0.0),
        };
        a.set_car_engine(engine_on, rpm);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn night_starts_at_the_configured_hours() {
        assert!(is_night(0.0));
        assert!(is_night(5.99));
        assert!(!is_night(6.0));
        assert!(!is_night(12.0));
        assert!(!is_night(19.99));
        assert!(is_night(20.0));
        assert!(is_night(23.5));
    }

    #[test]
    fn footstep_intervals_match_godot_constants() {
        assert_eq!(footstep_interval(false), 0.5);
        assert_eq!(footstep_interval(true), 0.33);
    }
}
