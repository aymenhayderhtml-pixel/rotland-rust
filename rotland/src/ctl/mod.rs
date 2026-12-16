//! rotctl (V3.1 C1): a text control port for the running game. Dev and test only: off unless the
//! game gets `--ctl` (or `--ctl=<port>`). It listens on 127.0.0.1 only. One line in, one short
//! line out: `tools/rot.sh <command>` sends it. Commands: see `help`.

mod cmd_act;
mod cmd_get;
mod cmd_check;
mod cmd_click;
mod cmd_region;
mod cmd_shot;
mod cmd_face;
mod cmd_goto;
mod cmd_move;
mod cmd_mount;
mod cmd_near;
mod cmd_pose;
mod cmd_ui;
mod cmd_set;
mod cmd_state;
mod cmd_world;
mod commands;
mod parse;
mod server;

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use crate::app::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};
use commands::Ctx;
use engine::{EngineArgs, Input};

/// The port when `--ctl` is given without a number.
pub const DEFAULT_PORT: u16 = 47011;

static LOG_RING: Mutex<Option<Arc<crash_report::SharedLogRing>>> = Mutex::new(None);
/// Recent game events (toasts, bleed-out) for `log`; the newest `EVENT_CAP` kept.
static EVENTS: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
const EVENT_CAP: usize = 200;

/// Records one game event line for `log`. A repeat of the newest line is skipped (toasts can repeat per frame).
pub fn push_event(text: &str) {
    let Ok(mut q) = EVENTS.lock() else { return };
    let line = format!("EVENT {text}");
    if q.back() == Some(&line) {
        return;
    }
    if q.len() >= EVENT_CAP {
        q.pop_front();
    }
    q.push_back(line);
}

/// Turns the port on when the game has `--ctl` or `--ctl=<port>`.
pub fn enable_from_args(args: &EngineArgs) {
    let port = if args.flag("--ctl") {
        Some(DEFAULT_PORT)
    } else {
        args.value("--ctl").and_then(|v| v.parse::<u16>().ok())
    };
    if let Some(port) = port {
        server::bind(port);
    }
}

/// Gives the port the game's log ring, so `log` can read the WARN and ERROR lines.
pub fn set_log_ring(ring: Arc<crash_report::SharedLogRing>) {
    if let Ok(mut guard) = LOG_RING.lock() {
        *guard = Some(ring);
    }
}

/// The last `n` WARN or ERROR log lines, then the game events (oldest first in each part).
fn log_tail(n: usize) -> Vec<String> {
    let mut lines: Vec<String> = match LOG_RING.lock().ok().and_then(|g| g.clone()) {
        Some(ring) => ring
            .snapshot()
            .into_iter()
            .filter(|l| l.contains(" WARN ") || l.contains(" ERROR "))
            .collect(),
        None => Vec::new(),
    };
    if let Ok(q) = EVENTS.lock() {
        lines.extend(q.iter().cloned());
    }
    lines[lines.len().saturating_sub(n)..].to_vec()
}

/// Once per frame, before the game's update: serves the waiting commands.
pub fn step(
    session: &mut SessionState,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
) {
    cmd_shot::finish();
    let mut ctx = Ctx { session, render, world, actors, play, ui };
    server::poll(&mut |line| commands::run(line, &mut ctx));
}

/// Once per frame, before the game's input: sends the queued `press` and `move` keys.
pub fn script_input(input: &mut Input) {
    cmd_move::script_input(input);
    cmd_click::script_input(input);
}
