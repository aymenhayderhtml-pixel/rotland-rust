//! The mystery's fragments in play (V3 W6): the notes and symbols drawn in the world, E reads them,
//! strange places speak at night, and the Fragments page lists what was found. Rules live in
//! `game::mystery`; the text and places in data/mystery.json.

mod spots;
#[cfg(test)]
mod tests;

pub use spots::{FragmentSpot, model_for, resolve_spots, world_point};

use glam::{Vec2, Vec3};
use game::mystery::{MysteryConfig, MysteryState};

use crate::hollow::config::HollowConfig;
use crate::hollow::play::{DoorAction, HollowPlay};
use crate::play::PlayState;

use crate::props::{Placed, PropLibrary};

/// How close a strange place must be to speak (metres).
pub const PLACE_TRIGGER_M: f32 = 6.0;

/// How close the player must be to the Hollow's door or heart for E (metres).
pub const HOLLOW_REACH_M: f32 = 2.5;

/// What one frame at the Hollow asks of the game: a prompt, a toast, E used, the ending choice now.
#[derive(Debug, Default)]
pub struct HollowFrame {
    pub prompt: Option<(String, f32)>,
    pub toast: Option<String>,
    pub used_e: bool,
    pub open_ending: bool,
}

/// What a read gives: the line, and the count toward the total.
#[derive(Clone, Debug, PartialEq)]
pub struct ReadLine {
    pub id: String,
    pub text: String,
    pub count: usize,
    pub total: usize,
}

/// The mystery config (None if data/mystery.json is broken), the player's finds and the drawn props.
pub struct MysteryPlay {
    config: Option<MysteryConfig>,
    state: MysteryState,
    /// Fragments placed in the world, built once on the first frame that has a model pack.
    spots: Vec<FragmentSpot>,
    props: Vec<(String, Placed)>,
    spots_ready: bool,
    /// The Hollow's rules (None if data/hollow.json is broken).
    pub hollow_cfg: Option<HollowConfig>,
    /// The Hollow's door and heart in world metres, set by the renderer once the mine is built.
    pub hollow_at: Option<(Vec3, Vec3)>,
    /// The Hollow's saved state: the door, the heart, the ending (saved under "hollow").
    pub hollow: HollowPlay,
}

impl MysteryPlay {
    pub fn load() -> Self {
        let config = MysteryConfig::from_repo().map_err(|e| log::warn!("mystery: {e}")).ok();
        let hollow_cfg = HollowConfig::from_repo().map_err(|e| log::warn!("hollow: {e}")).ok();
        Self { hollow_cfg, ..Self::with_config(config) }
    }

    pub(crate) fn with_config(config: Option<MysteryConfig>) -> Self {
        Self {
            config,
            state: MysteryState::default(),
            spots: Vec::new(),
            props: Vec::new(),
            spots_ready: false,
            hollow_cfg: None,
            hollow_at: None,
            hollow: HollowPlay::default(),
        }
    }

    pub fn state(&self) -> &MysteryState {
        &self.state
    }

    /// Fragments in the whole mystery (0 if the data is broken).
    pub fn total(&self) -> usize {
        self.config.as_ref().map_or(0, MysteryConfig::total)
    }

    pub fn to_save(&self) -> serde_json::Value {
        let mut v = self.state.to_save();
        if let Some(obj) = v.as_object_mut() {
            obj.insert("hollow".into(), serde_json::to_value(&self.hollow).unwrap_or(serde_json::Value::Null));
        }
        v
    }

    /// Old saves (no value) start with nothing found and the Hollow shut.
    pub fn load_save(&mut self, v: &serde_json::Value) {
        self.state = MysteryState::from_save(v);
        self.hollow = v.get("hollow").and_then(|h| serde_json::from_value(h.clone()).ok()).unwrap_or_default();
    }

    /// The keycard item that opens the Hollow's door (data/hollow.json).
    pub fn keycard_item(&self) -> Option<&str> {
        self.hollow_cfg.as_ref().map(|c| c.keycard_item.as_str())
    }

    /// The white fade's alpha now (0 to 1).
    pub fn hollow_fade(&self) -> f32 {
        self.hollow.fade.alpha()
    }

    /// One frame at the Hollow (V3 W6): the fade runs, E at the sealed door (keycard + fragments) or at
    /// the heart (its line, the fade, then the ending choice). `active` is false while another prompt shows.
    pub fn hollow_frame(&mut self, ppos: Vec3, has_keycard: bool, active: bool, e: bool, dt: f32) -> HollowFrame {
        let mut out = HollowFrame::default();
        self.hollow.tick_fade(dt);
        if self.hollow.fade_done() && !self.hollow.ending_offered {
            self.hollow.ending_offered = true;
            out.open_ending = true;
        }
        let (Some(cfg), Some((door, heart))) = (self.hollow_cfg.as_ref(), self.hollow_at) else {
            return out;
        };
        if !active {
            return out;
        }
        if !self.hollow.opened {
            let dist = ppos.distance(door);
            if dist < HOLLOW_REACH_M {
                out.prompt = Some(("[E] Open the sealed door".into(), dist));
                if e {
                    out.used_e = true;
                    let fragments = self.state.count();
                    if let DoorAction::Refused(line) = self.hollow.try_door(cfg, has_keycard, fragments) {
                        out.toast = Some(line);
                    }
                }
            }
        } else if !self.hollow.heart_touched {
            let dist = ppos.distance(heart);
            if dist < HOLLOW_REACH_M {
                out.prompt = Some(("[E] Touch the heart".into(), dist));
                if e {
                    out.used_e = true;
                    out.toast = self.hollow.touch_heart(cfg, &mut self.state);
                }
            }
        }
        out
    }

    /// Places the fragments once: `to_world` turns a place (territory or inside world id, metres) into
    /// world metres. Returns the unread props to draw this frame.
    pub fn dressed_props(
        &mut self,
        device: &wgpu::Device,
        pack: Option<&pack::ModelPack>,
        library: &mut PropLibrary,
        to_world: impl Fn(&str, Vec2) -> Option<Vec3>,
    ) -> Vec<Placed> {
        if !self.spots_ready {
            let (Some(pack), Some(config)) = (pack, self.config.as_ref()) else {
                return Vec::new();
            };
            self.spots_ready = true;
            for spot in resolve_spots(config, to_world) {
                let Some(model) = model_for(spot.kind) else {
                    self.spots.push(spot);
                    continue;
                };
                if let Some(slot) = library.get(device, pack, model, false) {
                    let placed = library.place(slot, spot.position, spot.yaw, config.prop_scale);
                    self.props.push((spot.id.clone(), placed));
                }
                self.spots.push(spot);
            }
            log::info!("mystery: {} fragment props", self.props.len());
        }
        self.props.iter().filter(|(id, _)| !self.state.found.contains(id)).map(|(_, p)| *p).collect()
    }

    /// The unread fragments within `max_m` of `at` (E reads a note or symbol there).
    /// World point of a fragment spot by its id (V3.1 bot scenes stand beside it). None when unknown.
    pub fn spot_position(&self, id: &str) -> Option<Vec3> {
        self.spots.iter().find(|s| s.id == id).map(|s| s.position)
    }

    /// The sealed Hollow door's world point (V3.1 bot scenes stand beside it). None when there is no Hollow.
    pub fn hollow_door(&self) -> Option<Vec3> {
        self.hollow_at.map(|(door, _)| door)
    }

    /// True once the Hollow door is open (V3.1 bot scenes check it).
    pub fn hollow_opened(&self) -> bool {
        self.hollow.opened
    }

    /// Test only (bot scenes): marks `n` fragments found under made-up ids.
    pub fn grant(&mut self, n: usize) {
        for i in 0..n {
            self.state.find(&format!("bot_{i}"));
        }
    }

    pub fn near_reads(&self, at: Vec3, max_m: f32) -> Vec<&FragmentSpot> {
        let r2 = max_m * max_m;
        self.spots
            .iter()
            .filter(|s| s.kind != game::mystery::FragmentKind::Place)
            .filter(|s| !self.state.found.contains(&s.id) && s.position.distance_squared(at) <= r2)
            .collect()
    }

    /// Reads one fragment: its line on the first read, None if it was read before or is unknown.
    pub fn read(&mut self, id: &str) -> Option<ReadLine> {
        let text = self.config.as_ref()?.find(id)?.text.clone();
        if !self.state.find(id) {
            return None;
        }
        Some(ReadLine { id: id.to_string(), text, count: self.state.count(), total: self.total() })
    }

    /// A strange place speaks once when the player stands in it at night.
    pub fn place_line(&mut self, at: Vec3, night: bool) -> Option<ReadLine> {
        if !night {
            return None;
        }
        let r2 = PLACE_TRIGGER_M * PLACE_TRIGGER_M;
        let id = self
            .spots
            .iter()
            .find(|s| {
                s.kind == game::mystery::FragmentKind::Place
                    && !self.state.found.contains(&s.id)
                    && s.position.distance_squared(at) <= r2
            })
            .map(|s| s.id.clone())?;
        self.read(&id)
    }

    /// The toast after a first read: "Fragment N/24".
    pub fn toast(line: &ReadLine) -> String {
        format!("Fragment {}/{}", line.count, line.total)
    }

    /// The Fragments page: found lines in data order, "..." for the rest.
    pub fn page_lines(&self) -> Vec<String> {
        let Some(config) = self.config.as_ref() else {
            return Vec::new();
        };
        config
            .fragments
            .iter()
            .map(|f| if self.state.found.contains(&f.id) { f.text.clone() } else { "...".to_string() })
            .collect()
    }
}

/// How close E must be to read a note or symbol (metres).
pub const READ_REACH_M: f32 = 2.5;

/// The unread note or symbol within reach of the player, if any.
pub fn near_read_id(ps: &PlayState, at: Vec3) -> Option<String> {
    ps.mystery.near_reads(at, READ_REACH_M).first().map(|s| s.id.clone())
}

/// E read a note: its line on the first read (nothing on a repeat).
pub fn read_fragment(ps: &mut PlayState, id: &str) {
    if let Some(line) = ps.mystery.read(id) {
        announce(ps, &line);
    }
}

/// A strange place at night speaks once when the player stands in it.
pub fn place_frame(ps: &mut PlayState, at: Vec3, night: bool) {
    if let Some(line) = ps.mystery.place_line(at, night) {
        announce(ps, &line);
    }
}

/// The line as a toast ("Fragment N/24: text") and its Fragments journal entry.
fn announce(ps: &mut PlayState, line: &ReadLine) {
    let _ = ps.journal.unlock(game::journal::JournalCategory::Fragments, &line.id);
    ps.show_toast(format!("{}: {}", MysteryPlay::toast(line), line.text));
}
