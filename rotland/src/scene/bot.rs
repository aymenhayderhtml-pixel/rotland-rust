//! Runs a scene's `steps` inside the game (V3.1 T3-BOT). Set up by `scene::prepare`; the game calls
//! `script_input` before each frame's update (key presses and holds) and `run` inside update (the rest).
//! Results go to stdout and `<out>/steps.txt` through `steps::emit`.

use std::path::PathBuf;
use std::sync::Mutex;

use engine::Input;
use glam::Vec3;
use serde_json::{Value, json};
use winit::keyboard::KeyCode;

use super::steps::{self, Action, StepDef, StepRunner, Want};
use crate::app::state::{ActorsState, PlaySide, SessionState, UiState, WorldState};

/// Scene frames per second (the bot scenes run at a fixed 1/30 s step).
const HZ: f32 = 30.0;

struct Bot {
    scene: String,
    out: PathBuf,
    runner: StepRunner,
    frame: u64,
    pending: Vec<Action>,
    holds: Vec<(KeyCode, u64)>,
}

static BOT: Mutex<Option<Bot>> = Mutex::new(None);

/// Arms the steps of the scene `scene` (writes results to `out`). Does nothing when there are no steps.
pub fn arm(steps: &[StepDef], scene: &str, out: &str) {
    if steps.is_empty() {
        return;
    }
    let bot = Bot {
        scene: scene.to_string(),
        out: PathBuf::from(out),
        runner: StepRunner::new(steps),
        frame: 0,
        pending: Vec::new(),
        holds: Vec::new(),
    };
    if let Ok(mut guard) = BOT.lock() {
        *guard = Some(bot);
    }
}

/// Once per frame, before update: starts the frame's key presses and holds, ends the holds that are over,
/// and queues the other actions for `run`.
pub fn script_input(input: &mut Input) {
    let Ok(mut guard) = BOT.lock() else { return };
    let Some(bot) = guard.as_mut() else { return };
    bot.frame += 1;
    let frame = bot.frame;
    bot.holds.retain(|(key, until)| {
        let keep = *until > frame;
        if !keep {
            input.script_hold(*key, false);
        }
        keep
    });
    for action in bot.runner.due(frame) {
        match action {
            Action::Press { key } => match key_code(&key) {
                Some(code) => input.script_press(code),
                None => log::warn!("bot step: no key '{key}'"),
            },
            Action::Hold { key, seconds } => match key_code(&key) {
                Some(code) => {
                    input.script_hold(code, true);
                    bot.holds.push((code, frame + (seconds * HZ).ceil() as u64));
                }
                None => log::warn!("bot step: no key '{key}'"),
            },
            other => bot.pending.push(other),
        }
    }
}

/// Once per frame, inside update: does the queued actions (teleport, day skip, save, load, grant, expect).
pub fn run(
    session: &mut SessionState,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
) {
    let (todo, scene, out) = {
        let Ok(mut guard) = BOT.lock() else { return };
        let Some(bot) = guard.as_mut() else { return };
        (std::mem::take(&mut bot.pending), bot.scene.clone(), bot.out.clone())
    };
    for action in todo {
        match action {
            Action::Teleport { x, z, near } => {
                // A named spot keeps its own height (the Hollow door is underground); x,z use the ground.
                let spot = match (x, z, near) {
                    (Some(x), Some(z), _) => Some(Vec3::new(x, world.height(x, z), z)),
                    (_, _, Some(id)) => play
                        .play
                        .as_ref()
                        .and_then(|p| if id == "hollow_door" { p.mystery.hollow_door() } else { p.mystery.spot_position(&id) }),
                    _ => None,
                };
                match (spot, actors.player_ctrl.as_mut()) {
                    (Some(at), Some(p)) => {
                        p.position = at + Vec3::Y * 0.1;
                        p.velocity = Vec3::ZERO;
                    }
                    (None, _) => log::warn!("bot step: teleport target not known in {scene}"),
                    (_, None) => log::warn!("bot step: no player yet in {scene}"),
                }
            }
            Action::Skipday => {
                let hour = play.clock.hour;
                let hours = if hour < 6.0 { 6.0 - hour } else { 30.0 - hour };
                let _ = play.clock.advance_hours(hours);
            }
            Action::Save => crate::app::save_load::save_now(session, world, actors, play),
            Action::Load => {
                let slot = session.active_slot;
                let action = crate::menus::MenuAction::Continue { slot };
                crate::app::save_load::menu_action(action, session, world, actors, play, ui);
            }
            Action::Grant { what, value } => {
                if Want::parse(&what) == Some(Want::Fragments)
                    && let Some(ps) = play.play.as_mut()
                {
                    ps.mystery.grant(value.as_u64().unwrap_or(0) as usize);
                }
            }
            Action::Expect { what, value } => {
                let got = observe(&what, &value, play);
                let line = steps::judge(&scene, &what, &value, &got);
                steps::emit(&out, &line);
            }
            Action::Press { .. } | Action::Hold { .. } | Action::Wait { .. } => {}
        }
    }
}

/// The value the game shows for one `expect` check. Unknown things read as "" (never equal to a value).
fn observe(what: &str, want: &Value, play: &PlaySide) -> Value {
    let Some(ps) = play.play.as_ref() else { return json!("") };
    match Want::parse(what) {
        Some(Want::Fragments) => json!(ps.mystery.state().count()),
        Some(Want::RegionDay) => json!(play.region_play.state.day),
        Some(Want::HasItem) => {
            let id = want.as_str().unwrap_or("");
            if ps.inventory.count(id) > 0 { json!(id) } else { json!("") }
        }
        Some(Want::HpAbove) => json!(ps.player_health),
        Some(Want::HollowOpen) => json!(if ps.mystery.hollow_opened() { "hollow" } else { "" }),
        // No simple inside-world lookup yet: always "" (no inside world).
        Some(Want::InsideWorld) | None => json!(""),
    }
}

fn key_code(name: &str) -> Option<KeyCode> {
    Some(match name {
        "E" => KeyCode::KeyE,
        "W" => KeyCode::KeyW,
        "A" => KeyCode::KeyA,
        "S" => KeyCode::KeyS,
        "D" => KeyCode::KeyD,
        "F7" => KeyCode::F7,
        "F10" => KeyCode::F10,
        _ => return None,
    })
}
