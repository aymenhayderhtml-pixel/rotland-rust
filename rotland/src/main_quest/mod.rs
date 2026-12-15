//! V10 N5: wires the main story "What happened at Sector 4" into play. A found story item
//! reads its note (a text panel and a journal page), finishing an act gives its reward and pins
//! the next place, and the final act shows the ending and its choice. V10 P3 RB adds the notes
//! lying in the five inside worlds as small props. Rules live in `game::main_quest`; numbers in
//! data/main_quest.json.

mod spots;

pub use spots::{StorySpot, pin_position};

use glam::Vec3;
use game::items::Inventory;
use game::journal::{Journal, JournalCategory};
use game::main_quest::{MainQuestConfig, MainQuestState, QuestEvent, QuestItem};
use rotland_ui::story_panel::StoryPanel;
use world::LootSpot;

use crate::app::state::WorldState;
use crate::mine::MineWorld;
use crate::props::{Placed, PropLibrary};
use spots::all_spots;

/// One drawn story prop and the note it shows.
struct NoteProp {
    note_id: String,
    placed: Placed,
}

/// The story config (None if data/main_quest.json is broken) and the player's progress.
pub struct MainQuest {
    config: Option<MainQuestConfig>,
    state: MainQuestState,
    /// The readable note page or the final choice (drawn by the HUD).
    panel: StoryPanel,
    /// The notes in the world, built once on the first frame.
    spots: Vec<StorySpot>,
    props: Vec<NoteProp>,
    props_ready: bool,
    /// The inside world to pin on the map after an act was finished.
    pending_pin: Option<String>,
}

impl MainQuest {
    pub fn load() -> Self {
        let config = MainQuestConfig::from_repo()
            .map_err(|e| log::warn!("main quest: {e}"))
            .ok();
        Self {
            config,
            state: MainQuestState::new(),
            panel: StoryPanel::default(),
            spots: Vec::new(),
            props: Vec::new(),
            props_ready: false,
            pending_pin: None,
        }
    }

    pub fn state(&self) -> &MainQuestState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut MainQuestState {
        &mut self.state
    }

    /// The inside world the map should pin next (the current act's world).
    pub fn pin_world(&self) -> Option<&str> {
        self.config.as_ref().and_then(|c| self.state.pin_world(c))
    }

    /// The note panel, for the HUD to draw.
    pub fn panel_mut(&mut self) -> &mut StoryPanel {
        &mut self.panel
    }

    /// True while a note or the ending choice is on screen.
    pub fn panel_open(&self) -> bool {
        self.panel.is_open()
    }

    /// The inside world to pin once (after an act was finished), if any.
    pub fn take_pending_pin(&mut self) -> Option<String> {
        self.pending_pin.take()
    }

    /// Handles one picked-up item. Returns the HUD lines to show (empty for other items).
    pub fn on_pickup(&mut self, item_id: &str, inventory: &mut Inventory, journal: &mut Journal) -> Vec<String> {
        let Some(config) = self.config.as_ref() else {
            return Vec::new();
        };
        let mut lines = Vec::new();
        for event in self.state.record_item(config, item_id) {
            match event {
                QuestEvent::NoteRead { note_id, title, text } => {
                    let _ = journal.unlock(JournalCategory::Notes, &note_id);
                    self.panel.show_note(&title, &text);
                }
                QuestEvent::ActDone { title, reward, .. } => {
                    give(&reward, inventory);
                    lines.push(format!("{title} complete. The next place is marked on your map."));
                    self.pending_pin = self.pin_world().map(str::to_string);
                }
                QuestEvent::Finished { title, text, choices, reward } => {
                    give(&reward, inventory);
                    let buttons = choices.iter().map(|c| (c.id.clone(), c.text.clone())).collect();
                    self.panel.show_ending(&title, &text, buttons);
                }
            }
        }
        lines
    }

    /// The player's answer on the final radio. Returns the text to show, if the choice was taken.
    pub fn choose(&mut self, choice_id: &str) -> Option<String> {
        let config = self.config.as_ref()?;
        self.state.choose(config, choice_id)
    }

    /// The note props drawn this frame: built once from the inside worlds, then only unread ones.
    pub fn dressed_props(
        &mut self,
        device: &wgpu::Device,
        pack: Option<&pack::ModelPack>,
        library: &mut PropLibrary,
        world: &WorldState,
        mine: Option<&MineWorld>,
    ) -> Vec<Placed> {
        self.open_ending_if_waiting();
        if !self.props_ready {
            let Some(pack) = pack else {
                return Vec::new();
            };
            let Some(config) = self.config.as_ref() else {
                return Vec::new();
            };
            self.props_ready = true;
            for spot in all_spots(config, world, mine) {
                if let Some(slot) = library.get(device, pack, &spot.model, false) {
                    let placed = library.place(slot, spot.position, spot.yaw, spot.scale);
                    self.props.push(NoteProp { note_id: spot.note_id.clone(), placed });
                }
                self.spots.push(spot);
            }
            log::info!("main quest: {} story props", self.props.len());
        }
        self.props
            .iter()
            .filter(|p| !self.state.is_read(&p.note_id))
            .map(|p| p.placed)
            .collect()
    }

    /// The unread note spots within `max_m` of `at`, as interactable loot spots (E reads them).
    pub fn near_spots(&self, at: Vec3, max_m: f32) -> Vec<LootSpot> {
        let r2 = max_m * max_m;
        self.spots
            .iter()
            .filter(|s| !self.state.is_read(&s.note_id) && s.position.distance_squared(at) <= r2)
            .map(StorySpot::loot_spot)
            .collect()
    }

    /// Shows the ending page again after a load, when the story is over but no choice was made
    /// (the panel itself is not saved).
    fn open_ending_if_waiting(&mut self) {
        let Some(config) = self.config.as_ref() else {
            return;
        };
        if self.panel.is_open() || !self.state.is_finished(config) || self.state.chosen().is_some() {
            return;
        }
        let buttons = config.ending.choices.iter().map(|c| (c.id.clone(), c.text.clone())).collect();
        self.panel.show_ending(&config.ending.title, &config.ending.text, buttons);
    }
}

fn give(items: &[QuestItem], inventory: &mut Inventory) {
    for item in items {
        inventory.add(&item.item, item.count);
    }
}
