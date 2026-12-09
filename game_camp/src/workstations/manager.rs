//! Placed workstations: queues per placed station, E interaction, ticking and saving (V10-W3 B5).
//!
//! Stations exist where a station build part stands. `sync_from_base` keeps one
//! runtime per placed part, keyed by the build part id, so placement, removal and
//! save/load all follow the existing building system.

use std::collections::{BTreeMap, BTreeSet};

use glam::Vec3;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use game_core::items::Inventory;

use crate::building::BaseState;

use super::config::{
    StationDef, StationItem, WorkstationsConfig, WorkstationsConfigData, WorkstationsLoadError,
};
use super::queue::{StationQueue, merge_item};

/// Save key of the workstation manager.
pub const WORKSTATIONS_SAVE_ID: &str = "workstations";
/// Default reach when a station definition has none.
pub const USE_REACH: f32 = 2.5;
/// How much the player must face a station to use it.
pub const USE_FACING_DOT: f32 = 0.3;

/// One station standing in the world.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedStation {
    pub part_id: u32,
    pub kind: String,
    pub position: Vec3,
    pub queue: StationQueue,
    /// Seconds of passive production banked (rain collector).
    pub passive_elapsed: f32,
    /// Passive items waiting to be collected.
    pub passive_ready: u32,
}

/// Something a finished job did, for toasts and skill XP.
#[derive(Clone, Debug, PartialEq)]
pub struct StationEvent {
    pub part_id: u32,
    pub kind: String,
    pub name: String,
    pub outputs: Vec<StationItem>,
    pub xp_skill: String,
    pub xp: f32,
}

/// What pressing E at a station did.
#[derive(Clone, Debug, PartialEq)]
pub enum UseOutcome {
    Collected(Vec<StationItem>),
    Started { recipe: String, name: String },
    Full,
    Missing,
    Nothing,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StationSave {
    part_id: u32,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    queue: StationQueue,
    #[serde(default)]
    passive_elapsed: f32,
    #[serde(default)]
    passive_ready: u32,
}

/// All placed workstations and their queues.
#[derive(Clone, Debug, Default)]
pub struct WorkstationManager {
    config: WorkstationsConfigData,
    stations: BTreeMap<u32, PlacedStation>,
    /// Queues read from a save, waiting for their build part to appear.
    restored: BTreeMap<u32, StationSave>,
}

impl WorkstationManager {
    pub fn new(config: WorkstationsConfigData) -> Self {
        Self {
            config,
            stations: BTreeMap::new(),
            restored: BTreeMap::new(),
        }
    }

    /// Loads `data/workstations.json` from the repository root.
    pub fn from_repo() -> Result<Self, WorkstationsLoadError> {
        Ok(Self::new(WorkstationsConfig::from_repo()?))
    }

    pub fn config(&self) -> &WorkstationsConfigData {
        &self.config
    }

    pub fn placed(&self) -> &BTreeMap<u32, PlacedStation> {
        &self.stations
    }

    pub fn station(&self, part_id: u32) -> Option<&PlacedStation> {
        self.stations.get(&part_id)
    }

    pub fn def(&self, kind: &str) -> Option<&StationDef> {
        self.config.stations.get(kind)
    }

    /// True when this build part id is one of our station kinds.
    pub fn is_station_part(&self, part: &str) -> bool {
        self.config.stations.contains_key(part)
    }

    /// Matches the stations to the station parts standing in the base:
    /// new parts get a runtime (with their saved queue if there is one) and
    /// runtimes of removed parts are dropped.
    pub fn sync_from_base(&mut self, base: &BaseState) {
        let mut alive = BTreeSet::new();
        for part in &base.parts {
            if !self.is_station_part(&part.part) {
                continue;
            }
            alive.insert(part.id);
            let position = base
                .world_transform_id(part.id)
                .map(|(p, _)| p)
                .unwrap_or(part.position);
            if let Some(station) = self.stations.get_mut(&part.id) {
                station.kind = part.part.clone();
                station.position = position;
            } else {
                let saved = self.restored.remove(&part.id);
                let mut station = PlacedStation {
                    part_id: part.id,
                    kind: part.part.clone(),
                    position,
                    queue: StationQueue::new(),
                    passive_elapsed: 0.0,
                    passive_ready: 0,
                };
                if let Some(saved) = saved {
                    station.queue = saved.queue;
                    station.passive_elapsed = saved.passive_elapsed;
                    station.passive_ready = saved.passive_ready;
                }
                self.stations.insert(part.id, station);
            }
        }
        self.stations.retain(|id, _| alive.contains(id));
    }

    /// Advances every station queue and passive producer by `dt` seconds.
    pub fn tick(&mut self, dt: f32) -> Vec<StationEvent> {
        let mut events = Vec::new();
        if dt <= 0.0 {
            return events;
        }
        for (part_id, station) in &mut self.stations {
            let Some(def) = self.config.stations.get(&station.kind).cloned() else {
                continue;
            };
            for done in station.queue.tick(dt) {
                events.push(StationEvent {
                    part_id: *part_id,
                    kind: station.kind.clone(),
                    name: done.name,
                    outputs: done.outputs,
                    xp_skill: done.xp_skill,
                    xp: done.xp,
                });
            }
            if let Some(passive) = &def.passive
                && passive.seconds > 0.0
            {
                if station.passive_ready < passive.max {
                    station.passive_elapsed += dt;
                    while station.passive_elapsed >= passive.seconds
                        && station.passive_ready < passive.max
                    {
                        station.passive_elapsed -= passive.seconds;
                        station.passive_ready += 1;
                    }
                }
                if station.passive_ready >= passive.max {
                    station.passive_elapsed = station.passive_elapsed.min(passive.seconds);
                }
            }
        }
        events
    }

    /// Nearest station in front of the player, within its own reach.
    pub fn nearest(&self, pos: Vec3, facing: Vec3) -> Option<u32> {
        let flat = Vec3::new(facing.x, 0.0, facing.z).normalize_or_zero();
        let mut best: Option<(u32, f32)> = None;
        for (id, station) in &self.stations {
            let to = station.position - pos;
            if to.y.abs() > 2.5 {
                continue; // a station upstairs is not used from below
            }
            let flat_to = Vec3::new(to.x, 0.0, to.z);
            let dist = flat_to.length();
            let range = self
                .config
                .stations
                .get(&station.kind)
                .map(|d| d.range)
                .unwrap_or(USE_REACH);
            if dist > range {
                continue;
            }
            if flat != Vec3::ZERO && flat_to.normalize_or_zero().dot(flat) < USE_FACING_DOT {
                continue;
            }
            if best.is_none_or(|(_, best_d)| dist < best_d) {
                best = Some((*id, dist));
            }
        }
        best.map(|(id, _)| id)
    }

    /// The "[E] ..." line for a station, or None when it is not a station.
    pub fn prompt(&self, part_id: u32, bag: &Inventory) -> Option<String> {
        let station = self.stations.get(&part_id)?;
        let def = self.config.stations.get(&station.kind)?;
        let name = &def.name;
        if station.passive_ready > 0 || !station.queue.ready().is_empty() {
            return Some(format!("[E] {name}: collect"));
        }
        if let Some(job) = station.queue.front() {
            let pct = (job.progress() * 100.0) as u32;
            return Some(format!("[E] {name}: {} {pct}%", job.name));
        }
        for recipe in &def.recipes {
            if recipe.inputs.iter().all(|i| bag.has(&i.id, i.count)) {
                return Some(format!("[E] {name}: {}", recipe.name));
            }
        }
        def.recipes.first().map(|recipe| {
            let need = recipe
                .inputs
                .iter()
                .map(StationItem::label)
                .collect::<Vec<_>>()
                .join(", ");
            format!("[E] {name}: needs {need}")
        })
    }

    /// E at a station: collect what is ready first, otherwise start the first
    /// recipe the bag can supply. Takes the inputs out of the bag.
    pub fn use_station(&mut self, part_id: u32, bag: &mut Inventory) -> UseOutcome {
        let Some(kind) = self.stations.get(&part_id).map(|s| s.kind.clone()) else {
            return UseOutcome::Nothing;
        };
        let Some(def) = self.config.stations.get(&kind).cloned() else {
            return UseOutcome::Nothing;
        };
        let Some(station) = self.stations.get_mut(&part_id) else {
            return UseOutcome::Nothing;
        };

        let mut collected = Vec::new();
        let ready = station.queue.take_ready();
        for item in ready {
            let leftover = bag.add(&item.id, item.count);
            let got = item.count - leftover;
            if got > 0 {
                collected.push(StationItem::new(item.id.clone(), got));
            }
            if leftover > 0 {
                merge_item(station.queue.ready_mut(), &item.id, leftover);
            }
        }
        if let Some(passive) = &def.passive
            && station.passive_ready > 0
        {
            let leftover = bag.add(&passive.item, station.passive_ready);
            let got = station.passive_ready - leftover;
            station.passive_ready = leftover;
            if got > 0 {
                collected.push(StationItem::new(passive.item.clone(), got));
            }
        }
        if !collected.is_empty() {
            return UseOutcome::Collected(collected);
        }

        if def.recipes.is_empty() {
            // passive-only station with nothing to collect yet
            return UseOutcome::Nothing;
        }
        if station.queue.len() >= def.max_queue {
            return UseOutcome::Full;
        }
        for recipe in &def.recipes {
            if recipe.inputs.iter().all(|i| bag.has(&i.id, i.count)) {
                for input in &recipe.inputs {
                    bag.remove(&input.id, input.count);
                }
                station.queue.enqueue(recipe);
                return UseOutcome::Started {
                    recipe: recipe.id.clone(),
                    name: recipe.name.clone(),
                };
            }
        }
        UseOutcome::Missing
    }

    /// Writes every station queue (part ids are stable in the base save).
    pub fn to_save(&self) -> Value {
        let list: Vec<StationSave> = self
            .stations
            .values()
            .map(|s| StationSave {
                part_id: s.part_id,
                kind: s.kind.clone(),
                queue: s.queue.clone(),
                passive_elapsed: s.passive_elapsed,
                passive_ready: s.passive_ready,
            })
            .collect();
        serde_json::to_value(list).unwrap_or(Value::Array(Vec::new()))
    }

    /// Reads saved queues; they attach to their parts on the next sync.
    pub fn from_save(&mut self, data: &Value) {
        let list: Vec<StationSave> = serde_json::from_value(data.clone()).unwrap_or_default();
        self.restored = list.into_iter().map(|s| (s.part_id, s)).collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::PlacedPart;
    use game_core::items::ItemRegistry;
    use std::sync::Arc;

    /// A bag that knows the few items the tests use.
    fn bag() -> Inventory {
        let registry = ItemRegistry::from_json(
            r#"{
                "iron_ore": {"name": "Iron Ore", "maxStack": 20, "weight": 1.0},
                "iron_ingot": {"name": "Iron Ingot", "maxStack": 20, "weight": 1.5}
            }"#,
        )
        .unwrap();
        Inventory::with_registry(Arc::new(registry))
    }

    fn manager() -> WorkstationManager {
        let cfg = WorkstationsConfig::from_json(
            r#"{
                "stations": {
                    "furnace": {
                        "name": "Furnace",
                        "range": 2.5,
                        "recipes": [
                            {"id": "smelt_iron", "name": "Iron Ingot",
                             "inputs": [{"id": "iron_ore", "count": 2}],
                             "outputs": [{"id": "iron_ingot", "count": 1}],
                             "seconds": 10}
                        ]
                    }
                }
            }"#,
        )
        .unwrap();
        WorkstationManager::new(cfg)
    }

    fn part(id: u32, name: &str) -> PlacedPart {
        PlacedPart {
            id,
            part: name.to_string(),
            position: Vec3::new(id as f32, 0.0, 0.0),
            ..PlacedPart::default()
        }
    }

    #[test]
    fn sync_adds_and_drops_stations() {
        let mut m = manager();
        let mut base = BaseState::default();
        base.parts.push(part(1, "furnace"));
        base.parts.push(part(2, "wall"));
        m.sync_from_base(&base);
        assert_eq!(m.placed().len(), 1);
        assert_eq!(m.station(1).unwrap().kind, "furnace");

        base.parts.clear();
        m.sync_from_base(&base);
        assert!(m.placed().is_empty());
    }

    #[test]
    fn use_takes_inputs_and_queues() {
        let mut m = manager();
        let mut base = BaseState::default();
        base.parts.push(part(1, "furnace"));
        m.sync_from_base(&base);
        let mut bag = bag();
        assert_eq!(m.use_station(1, &mut bag), UseOutcome::Missing);
        bag.add("iron_ore", 2);
        let out = m.use_station(1, &mut bag);
        assert!(matches!(out, UseOutcome::Started { .. }));
        assert!(!bag.has("iron_ore", 1));
    }

    #[test]
    fn finished_outputs_wait_for_collection() {
        let mut m = manager();
        let mut base = BaseState::default();
        base.parts.push(part(1, "furnace"));
        m.sync_from_base(&base);
        let mut bag = bag();
        bag.add("iron_ore", 2);
        m.use_station(1, &mut bag);
        let events = m.tick(11.0);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].name, "Iron Ingot");
        assert!(m.use_station(1, &mut bag) != UseOutcome::Nothing);
        assert!(bag.has("iron_ingot", 1));
    }

    #[test]
    fn save_round_trip_keeps_the_queue() {
        let mut m = manager();
        let mut base = BaseState::default();
        base.parts.push(part(1, "furnace"));
        m.sync_from_base(&base);
        let mut bag = bag();
        bag.add("iron_ore", 2);
        m.use_station(1, &mut bag);
        m.tick(4.0);
        let saved = m.to_save();

        let mut fresh = manager();
        fresh.from_save(&saved);
        fresh.sync_from_base(&base);
        let station = fresh.station(1).unwrap();
        assert_eq!(station.queue.len(), 1);
        assert!(station.queue.front().unwrap().elapsed >= 4.0);
    }
}
