use std::collections::HashSet;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

/// One scripted pointer step for the UI (rotctl `click`). `x`, `y` are window pixels (as `shot` pictures).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScriptedPointer {
    Move { x: f32, y: f32 },
    Button { x: f32, y: f32, button: MouseButton, down: bool },
}

/// Keyboard and mouse state for one frame. Keys are physical (the same place on any keyboard layout).
#[derive(Default)]
pub struct Input {
    held: HashSet<KeyCode>,
    pressed: HashSet<KeyCode>,
    mouse_held: HashSet<MouseButton>,
    mouse_pressed: HashSet<MouseButton>,
    /// Mouse movement since the last frame, in raw device units.
    pub mouse_delta: (f32, f32),
    pub wheel: f32,
    /// Keys a SCRIPTED run holds (`script_hold`) or presses this frame (`script_press`). Only the
    /// `--horse=tame|home` runs call these; `script_release_all` clears them at the end of a run.
    scripted_held: HashSet<KeyCode>,
    scripted_pressed: HashSet<KeyCode>,
    /// Mouse buttons a SCRIPTED run holds or presses (rotctl `press lmb`); cleared like the keys.
    scripted_mouse: HashSet<MouseButton>,
    scripted_mouse_pressed: HashSet<MouseButton>,
    /// Pointer steps a SCRIPTED run queues for the UI; `take_scripted_pointer` hands them to egui once.
    scripted_pointer: Vec<ScriptedPointer>,
}

impl Input {
    pub fn held(&self, key: KeyCode) -> bool {
        self.held.contains(&key) || self.scripted_held.contains(&key)
    }

    /// True only on the frame the key went down.
    pub fn pressed(&self, key: KeyCode) -> bool {
        self.pressed.contains(&key) || self.scripted_pressed.contains(&key)
    }

    /// The keys that went down this frame (key rebinding waits for one).
    pub fn pressed_keys(&self) -> Vec<KeyCode> {
        self.pressed.iter().chain(self.scripted_pressed.iter()).copied().collect()
    }

    /// SCRIPTED RUNS ONLY (`--horse=tame|home`): holds or releases a key as if the player did.
    /// Real keys still work alongside it. The engine calls `Game::script_input` before `update`.
    pub fn script_hold(&mut self, key: KeyCode, down: bool) {
        if down {
            self.scripted_held.insert(key);
        } else {
            self.scripted_held.remove(&key);
        }
    }

    /// SCRIPTED RUNS ONLY: a single key press for this frame, as a real key press gives.
    pub fn script_press(&mut self, key: KeyCode) {
        self.scripted_pressed.insert(key);
    }

    /// SCRIPTED RUNS ONLY: releases every scripted key (the run's last frame).
    pub fn script_release_all(&mut self) {
        self.scripted_held.clear();
        self.scripted_pressed.clear();
        self.scripted_mouse.clear();
        self.scripted_mouse_pressed.clear();
    }

    pub fn mouse_held(&self, button: MouseButton) -> bool {
        self.mouse_held.contains(&button) || self.scripted_mouse.contains(&button)
    }

    pub fn mouse_pressed(&self, button: MouseButton) -> bool {
        self.mouse_pressed.contains(&button) || self.scripted_mouse_pressed.contains(&button)
    }

    /// SCRIPTED RUNS ONLY (rotctl): holds or releases a mouse button, as the player would.
    pub fn script_mouse(&mut self, button: MouseButton, down: bool) {
        if down {
            self.scripted_mouse.insert(button);
            self.scripted_mouse_pressed.insert(button);
        } else {
            self.scripted_mouse.remove(&button);
        }
    }

    /// SCRIPTED RUNS ONLY (rotctl): queues a pointer move or button edge for egui this frame.
    pub fn script_pointer(&mut self, step: ScriptedPointer) {
        self.scripted_pointer.push(step);
    }

    /// The pointer steps queued since the last call (the UI pass takes them once per frame).
    pub fn take_scripted_pointer(&mut self) -> Vec<ScriptedPointer> {
        std::mem::take(&mut self.scripted_pointer)
    }

    pub(crate) fn key(&mut self, key: KeyCode, down: bool) {
        if down {
            if self.held.insert(key) {
                self.pressed.insert(key);
            }
        } else {
            self.held.remove(&key);
        }
    }

    pub(crate) fn button(&mut self, button: MouseButton, down: bool) {
        if down {
            if self.mouse_held.insert(button) {
                self.mouse_pressed.insert(button);
            }
        } else {
            self.mouse_held.remove(&button);
        }
    }

    /// Called after each frame: one-frame events are cleared.
    pub(crate) fn end_frame(&mut self) {
        self.pressed.clear();
        self.scripted_pressed.clear();
        self.mouse_pressed.clear();
        self.scripted_mouse_pressed.clear();
        self.mouse_delta = (0.0, 0.0);
        self.wheel = 0.0;
    }
}
