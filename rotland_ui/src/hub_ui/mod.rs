// Helper methods and fields here are used by screens, HUD overlays, and tests

//! egui 0.37 UI for player hub screens: Bag, Skills, Bounties, Profile, Trunk, and Dogs.
//! Follows Godot layouts, colors, and styles from scripts/UI/ and scripts/Dogs/.

mod action;
pub mod bag_tools;
mod draw;
mod draw_bag;
mod draw_bag_details;
mod draw_bag_toolbar;
mod draw_crafting;
mod draw_bounties;
mod draw_dog;
mod draw_factions;
mod draw_journal;
mod draw_overlays;
mod draw_profile;
mod draw_skills;
mod draw_trunk;
mod draw_wearing;
pub mod item_text;
mod screen;
mod skills_tree;
mod state;
mod view;

#[cfg(test)]
mod tests;

pub use action::{DogCommand, HubAction};
pub use draw::{draw, draw_overlays};
pub use screen::{HubScreen, HubTab};
pub use state::HubUiState;
pub use view::{CarryView, DogView, FactionRepView, HubView};
