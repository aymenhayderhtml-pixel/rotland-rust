//! The Journal tab of the player hub (V10 P6): pages of entries that unlock the first time
//! the player sees or does something. Text comes from data/journal.json; the save keeps the ids.

use engine::egui::{self, Color32, CornerRadius, Frame, Margin, RichText, ScrollArea, Stroke};
use game::journal::{Journal, JournalCategory, JournalEntry};

use super::state::HubUiState;
use super::view::HubView;

const GREEN: Color32 = Color32::from_rgb(143, 194, 74);
const WHITE_TEXT: Color32 = Color32::from_rgb(230, 232, 235);
const TEXT: Color32 = Color32::from_rgb(210, 214, 220);
const DIM: Color32 = Color32::from_rgb(160, 165, 170);
const WEAK: Color32 = Color32::from_rgb(224, 168, 92);

/// Draws the Journal tab: the page tabs, the unlocked entries and the selected entry's text.
pub fn draw_journal(ui: &mut egui::Ui, state: &mut HubUiState, view: &HubView) {
    let Some(journal) = view.journal else {
        ui.label(RichText::new("Journal unavailable.").size(14.0).color(DIM));
        return;
    };
    draw_page_tabs(ui, state, journal);
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(8.0);

    let category = state.journal_category();
    let entries = journal.entries(category);
    // V3 W6: the Fragments page shows "..." rows for the fragments not found yet.
    let hidden = if category == JournalCategory::Fragments {
        journal.total_count(category).saturating_sub(journal.unlocked_count(category))
    } else {
        0
    };
    if entries.is_empty() && hidden == 0 {
        draw_empty(
            ui,
            state.journal_category(),
            journal.total_count(state.journal_category()),
        );
        return;
    }
    state.journal_index = state.journal_index.min(entries.len().saturating_sub(1));
    ui.horizontal_top(|ui| {
        draw_entry_list(ui, state, &entries, hidden);
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(10.0);
        if let Some(entry) = entries.get(state.journal_index) {
            draw_entry_page(ui, entry);
        }
    });
}

/// The page tabs, each with how many of its entries are unlocked.
fn draw_page_tabs(ui: &mut egui::Ui, state: &mut HubUiState, journal: &Journal) {
    ui.horizontal_wrapped(|ui| {
        for category in JournalCategory::ALL {
            let active = state.journal_category() == category;
            let unlocked = journal.unlocked_count(category);
            let total = journal.total_count(category);
            let label = if total == 0 {
                category.label().to_string()
            } else {
                format!("{} ({unlocked}/{total})", category.label())
            };
            let color = if active { GREEN } else { DIM };
            if ui
                .button(RichText::new(label).size(14.0).color(color))
                .clicked()
            {
                state.select_journal_category(category);
            }
        }
    });
}

/// The unlocked entries of the page, one selectable line each.
fn draw_entry_list(ui: &mut egui::Ui, state: &mut HubUiState, entries: &[&JournalEntry], hidden: usize) {
    ui.allocate_ui(egui::vec2(250.0, 440.0), |ui| {
        ScrollArea::vertical()
            .id_salt("journal_entries")
            .show(ui, |ui| {
                for (index, entry) in entries.iter().enumerate() {
                    let selected = index == state.journal_index;
                    let text = RichText::new(entry.name.as_str())
                        .size(15.0)
                        .color(if selected { GREEN } else { TEXT });
                    if ui.selectable_label(selected, text).clicked() {
                        state.select_journal_entry(index, entries.len());
                    }
                }
                for _ in 0..hidden {
                    ui.label(RichText::new("...").size(15.0).color(DIM));
                }
            });
    });
}

/// The text of one entry on the right, with its weak-spot box for zombies.
fn draw_entry_page(ui: &mut egui::Ui, entry: &JournalEntry) {
    ui.vertical(|ui| {
        ui.set_width(560.0);
        ui.label(
            RichText::new(entry.name.as_str())
                .size(22.0)
                .strong()
                .color(WHITE_TEXT),
        );
        ui.add_space(8.0);
        ui.label(RichText::new(entry.text.as_str()).size(14.0).color(TEXT));
        if let Some(weak) = &entry.weak {
            ui.add_space(12.0);
            Frame::NONE
                .fill(Color32::from_rgb(32, 30, 26))
                .inner_margin(Margin::same(10))
                .corner_radius(CornerRadius::same(6))
                .stroke(Stroke::new(1.0, Color32::from_rgb(90, 74, 45)))
                .show(ui, |ui| {
                    ui.set_width(500.0);
                    ui.label(RichText::new("Weak spot").size(13.0).strong().color(WEAK));
                    ui.label(RichText::new(weak.as_str()).size(14.0).color(TEXT));
                });
        }
    });
}

/// What an empty page says.
fn draw_empty(ui: &mut egui::Ui, category: JournalCategory, total: usize) {
    ui.vertical_centered(|ui| {
        ui.add_space(60.0);
        let text = if total == 0 {
            match category {
                JournalCategory::Notes => "No notes found yet.",
                JournalCategory::Fragments => "No fragments found yet.",
                _ => "This page has no entries in data/journal.json.",
            }
        } else {
            "Nothing here yet. Entries appear the first time you see or do something."
        };
        ui.label(RichText::new(text).size(15.0).color(DIM));
    });
}
