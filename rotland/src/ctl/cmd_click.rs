//! `click <x> <y> [lmb|rmb]`: moves the scripted cursor to a window pixel and clicks, so egui panels
//! (region map, bag) get it. One step per frame: move, press, release.

use std::collections::VecDeque;
use std::sync::Mutex;

use engine::Input;
use engine::input::ScriptedPointer;
use winit::event::MouseButton;

static STEPS: Mutex<VecDeque<ScriptedPointer>> = Mutex::new(VecDeque::new());

/// Queues the move and the click at window pixel (x, y), the same space as `shot` pictures. Returns the reply text.
pub fn click(x: f32, y: f32, right: bool) -> String {
    let button = if right { MouseButton::Right } else { MouseButton::Left };
    if let Ok(mut q) = STEPS.lock() {
        q.push_back(ScriptedPointer::Move { x, y });
        q.push_back(ScriptedPointer::Button { x, y, button, down: true });
        q.push_back(ScriptedPointer::Button { x, y, button, down: false });
    }
    format!("OK click {x:.0} {y:.0} {}", if right { "rmb" } else { "lmb" })
}

/// Once per frame, before update: sends the next queued pointer step to the UI.
pub fn script_input(input: &mut Input) {
    let Ok(mut q) = STEPS.lock() else { return };
    if let Some(step) = q.pop_front() {
        input.script_pointer(step);
    }
}
