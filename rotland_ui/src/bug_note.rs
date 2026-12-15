//! The bug note box (v3.1 T1): a one-line "What's wrong?" box that opens after F10.
//! Enter (or the Save button) saves the note, Esc (or Cancel) closes without one.
//! This only draws and reports the player's choice; the caller writes the file.

/// What the player did with the box this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteAction {
    None,
    Save,
    Cancel,
}

/// Draws the box over the game. `text` is the note being typed.
pub fn draw(ctx: &egui::Context, text: &mut String) -> NoteAction {
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        return NoteAction::Cancel;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
        return NoteAction::Save;
    }
    let mut action = NoteAction::None;
    egui::Window::new("What's wrong?")
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            let edit = ui.add(egui::TextEdit::singleline(&mut *text).desired_width(360.0));
            edit.request_focus();
            ui.horizontal(|ui| {
                if ui.button("Save (Enter)").clicked() {
                    action = NoteAction::Save;
                }
                if ui.button("Cancel (Esc)").clicked() {
                    action = NoteAction::Cancel;
                }
            });
        });
    action
}
