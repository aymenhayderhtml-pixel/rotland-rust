//! `press` and `move`: keys the game reads as if the player pressed them. Queued by a command,
//! sent by `script_input` at the start of the next frame.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use engine::Input;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

/// Keys and mouse buttons waiting to be sent, and the ones held down until a time.
#[derive(Default)]
struct Keys {
    /// (key, hold length); a zero length is a tap.
    queued: Vec<(KeyCode, Duration)>,
    holds: Vec<(KeyCode, Instant)>,
    queued_mouse: Vec<(MouseButton, Duration)>,
    mouse_holds: Vec<(MouseButton, Instant)>,
}

static KEYS: Mutex<Option<Keys>> = Mutex::new(None);

/// Queues one key or mouse press (`frames` at 60 per second; 0 = a tap). Returns the reply text.
/// Mouse buttons: `lmb`, `rmb`, `mmb` (e.g. `press lmb 60` holds attack for one second).
pub fn press(key: &str, frames: u32) -> String {
    let hold = Duration::from_secs_f32(frames as f32 / 60.0);
    let button = match key.to_ascii_lowercase().as_str() {
        "lmb" => Some(MouseButton::Left),
        "rmb" => Some(MouseButton::Right),
        "mmb" => Some(MouseButton::Middle),
        _ => None,
    };
    if let Some(button) = button {
        if let Ok(mut guard) = KEYS.lock() {
            guard.get_or_insert_with(Keys::default).queued_mouse.push((button, hold));
        }
        return format!("OK press {key} {frames}");
    }
    let Some(code) = key_code(key) else {
        return format!("ERR unknown key: {key}");
    };
    queue(code, hold);
    format!("OK press {key} {frames}")
}

/// Queues a walk: `fwd`, `back`, `left` or `right` for `seconds`.
pub fn walk(dir: &str, seconds: f32) -> String {
    let code = match dir {
        "fwd" => KeyCode::KeyW,
        "back" => KeyCode::KeyS,
        "left" => KeyCode::KeyA,
        "right" => KeyCode::KeyD,
        _ => return format!("ERR move: direction must be fwd, back, left or right (got {dir})"),
    };
    queue(code, Duration::from_secs_f32(seconds.max(0.0)));
    format!("OK move {dir} {seconds:.1}s")
}

fn queue(code: KeyCode, hold: Duration) {
    if let Ok(mut guard) = KEYS.lock() {
        guard.get_or_insert_with(Keys::default).queued.push((code, hold));
    }
}

/// Once per frame, before update: starts the queued keys and ends the holds that are over.
pub fn script_input(input: &mut Input) {
    let Ok(mut guard) = KEYS.lock() else { return };
    let keys = guard.get_or_insert_with(Keys::default);
    let now = Instant::now();
    keys.holds.retain(|(code, until)| {
        let keep = *until > now;
        if !keep {
            input.script_hold(*code, false);
        }
        keep
    });
    for (code, hold) in std::mem::take(&mut keys.queued) {
        if hold.is_zero() {
            input.script_press(code);
        } else {
            input.script_hold(code, true);
            // One press edge too: toggles (map, bag) read `pressed`, and fire once per press like a real key
            input.script_press(code);
            keys.holds.push((code, now + hold));
        }
    }
    keys.mouse_holds.retain(|(button, until)| {
        let keep = *until > now;
        if !keep {
            input.script_mouse(*button, false);
        }
        keep
    });
    for (button, hold) in std::mem::take(&mut keys.queued_mouse) {
        input.script_mouse(button, true);
        if hold.is_zero() {
            input.script_mouse(button, false);
        } else {
            keys.mouse_holds.push((button, now + hold));
        }
    }
}

/// Key names the commands accept: letters, digits, F1-F12, space, shift, ctrl, tab, enter, esc.
fn key_code(name: &str) -> Option<KeyCode> {
    const LETTERS: [KeyCode; 26] = [
        KeyCode::KeyA, KeyCode::KeyB, KeyCode::KeyC, KeyCode::KeyD, KeyCode::KeyE, KeyCode::KeyF,
        KeyCode::KeyG, KeyCode::KeyH, KeyCode::KeyI, KeyCode::KeyJ, KeyCode::KeyK, KeyCode::KeyL,
        KeyCode::KeyM, KeyCode::KeyN, KeyCode::KeyO, KeyCode::KeyP, KeyCode::KeyQ, KeyCode::KeyR,
        KeyCode::KeyS, KeyCode::KeyT, KeyCode::KeyU, KeyCode::KeyV, KeyCode::KeyW, KeyCode::KeyX,
        KeyCode::KeyY, KeyCode::KeyZ,
    ];
    const DIGITS: [KeyCode; 10] = [
        KeyCode::Digit0, KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4,
        KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9,
    ];
    const FKEYS: [KeyCode; 12] = [
        KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::F4, KeyCode::F5, KeyCode::F6,
        KeyCode::F7, KeyCode::F8, KeyCode::F9, KeyCode::F10, KeyCode::F11, KeyCode::F12,
    ];
    let lower = name.to_ascii_lowercase();
    let mut chars = lower.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        if c.is_ascii_lowercase() {
            return Some(LETTERS[(c as u8 - b'a') as usize]);
        }
        if let Some(d) = c.to_digit(10) {
            return Some(DIGITS[d as usize]);
        }
    }
    if let Some(n) = lower.strip_prefix('f').and_then(|n| n.parse::<usize>().ok())
        && (1..=12).contains(&n)
    {
        return Some(FKEYS[n - 1]);
    }
    Some(match lower.as_str() {
        "space" => KeyCode::Space,
        "shift" => KeyCode::ShiftLeft,
        "ctrl" => KeyCode::ControlLeft,
        "tab" => KeyCode::Tab,
        "enter" => KeyCode::Enter,
        "esc" => KeyCode::Escape,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_names_map() {
        assert_eq!(key_code("E"), Some(KeyCode::KeyE));
        assert_eq!(key_code("f10"), Some(KeyCode::F10));
        assert_eq!(key_code("3"), Some(KeyCode::Digit3));
        assert_eq!(key_code("space"), Some(KeyCode::Space));
        assert_eq!(key_code("nope"), None);
        assert_eq!(key_code("F13"), None);
    }
}
