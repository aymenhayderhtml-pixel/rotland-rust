//! The story panel (V10 P3 RB): a note or radio tape the player can read, and the final radio
//! choice with its two buttons. It opens over the HUD and closes with Esc (the ending waits for
//! a choice).

/// Width of the panel text in points.
const WIDTH_PTS: f32 = 520.0; // new: DECISIONS 2026-12-11 (readable note width)

/// What the panel shows: an open note page, or the ending with its choice buttons.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct StoryPanel {
    open: bool,
    title: String,
    text: String,
    /// The ending's buttons: (choice id, button text). Empty for a plain note.
    choices: Vec<(String, String)>,
}

impl StoryPanel {
    /// Opens a note page (closes any ending choice).
    pub fn show_note(&mut self, title: &str, text: &str) {
        self.open = true;
        self.title = title.to_string();
        self.text = text.to_string();
        self.choices.clear();
    }

    /// Opens the ending page with its choice buttons.
    pub fn show_ending(&mut self, title: &str, text: &str, choices: Vec<(String, String)>) {
        self.open = true;
        self.title = title.to_string();
        self.text = text.to_string();
        self.choices = choices;
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn close(&mut self) {
        self.open = false;
        self.choices.clear();
    }
}

/// Draws the open panel. Returns the id of the ending button the player clicked or picked with
/// 1 / 2 (the caller then records the choice).
pub fn draw(ctx: &egui::Context, panel: &mut StoryPanel) -> Option<String> {
    if !panel.open {
        return None;
    }
    // A note closes with Esc; the ending waits for one of its buttons.
    if panel.choices.is_empty() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        panel.close();
        return None;
    }
    let mut picked = None;
    let mut close = false;
    egui::Window::new(panel.title.as_str())
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.set_max_width(WIDTH_PTS);
            ui.label(panel.text.as_str());
            ui.add_space(8.0);
            if panel.choices.is_empty() {
                close = ui.button("Close (Esc)").clicked();
            } else {
                for (i, (id, text)) in panel.choices.iter().enumerate() {
                    if ui.button(format!("{}. {text}", i + 1)).clicked() {
                        picked = Some(id.clone());
                    }
                }
            }
        });
    // The same choices on the number keys (the mouse is held by the game while playing).
    if picked.is_none() {
        for (i, (id, _)) in panel.choices.iter().enumerate() {
            let key = match i {
                0 => egui::Key::Num1,
                1 => egui::Key::Num2,
                _ => continue,
            };
            if ctx.input(|inp| inp.key_pressed(key)) {
                picked = Some(id.clone());
            }
        }
    }
    if close || picked.is_some() {
        panel.close();
    }
    picked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_opens_and_closes() {
        let mut panel = StoryPanel::default();
        assert!(!panel.is_open());
        panel.show_note("Title", "Body");
        assert!(panel.is_open());
        assert!(panel.choices.is_empty());
        panel.close();
        assert!(!panel.is_open());
    }

    #[test]
    fn the_ending_offers_its_choices() {
        let mut panel = StoryPanel::default();
        panel.show_ending(
            "End",
            "Text",
            vec![("rescue".into(), "Call".into()), ("camp".into(), "Keep".into())],
        );
        assert!(panel.is_open());
        assert_eq!(panel.choices.len(), 2);
        assert_eq!(panel.choices[0].0, "rescue");
        // A note after the ending goes back to a plain page.
        panel.show_note("Note", "Body");
        assert!(panel.choices.is_empty());
    }
}
