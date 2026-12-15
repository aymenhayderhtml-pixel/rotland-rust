//! The town reclaim runtime (V10 N6): the reclaim state, the town circles from the world seed,
//! the kills counted this frame and the map marker of each overrun or freed town. Rules live in
//! `game_camp::reclaim`.

use std::collections::HashMap;

use game::economy::{StockEntry, TraderStock, Wallet};
use game::items::{Inventory, ItemRegistry};
use game::reclaim::{ReclaimConfig, ReclaimState};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use world::WorldGenerator;

/// One town circle in the drawn world. `id` is the living-world town id.
pub struct TownCircle {
    pub id: String,
    pub name: String,
    pub center: Vec2,
    pub radius: f32,
}

/// The reclaim runtime. Saved under `reclaim` (see `save_load.rs`).
#[derive(Default)]
pub struct ReclaimPlay {
    pub(super) state: ReclaimState,
    pub(super) cfg: Option<ReclaimConfig>,
    pub(super) towns: Vec<TownCircle>,
    pub(super) built: bool,
    /// Zombie kills since the last step (filled by the kill progress code).
    pub(super) pending_kills: u32,
    /// Map pin id and colour of each town's marker.
    pub(super) marks: HashMap<String, (u64, game::PinColor)>,
    /// Freed towns' outpost spots (town id, ground point at the town centre).
    pub(super) outposts: Vec<(String, Vec3)>,
    /// The outpost trader's small stock from data/reclaim.json.
    outpost_stock: Option<TraderStock>,
    /// The shop open now is an outpost's (its stock, not the camp's).
    pub shop_at_outpost: bool,
    /// Supply crates waiting at freed towns.
    pub supplies: Vec<SupplyDrop>,
}

/// One supply crate waiting at a freed town's outpost.
pub struct SupplyDrop {
    pub town: String,
    pub position: Vec3,
    pub loot: Vec<(String, u32)>,
}

/// One supply crate as saved (position as an array, so glam serde is not needed).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct SavedSupply {
    town: String,
    pos: [f32; 3],
    loot: Vec<(String, u32)>,
}

/// What one frame's supply crate interaction says.
pub struct SupplyPrompt {
    pub text: String,
    pub distance: f32,
    /// The player opened the crate this press.
    pub opened: bool,
}

impl ReclaimPlay {
    /// Reads the numbers and the town circles once from the world seed.
    pub fn ensure_built(&mut self, world_gen: &WorldGenerator) {
        if self.built {
            return;
        }
        self.built = true;
        match ReclaimConfig::from_repo() {
            Ok(cfg) => self.cfg = Some(cfg),
            Err(e) => log::warn!("reclaim: {e}; towns cannot be freed"),
        }
        self.towns = world_gen
            .towns()
            .iter()
            .map(|t| TownCircle {
                id: t.key.clone(),
                name: t.name.clone(),
                center: t.center,
                radius: t.radius,
            })
            .collect();
        if let Some(cfg) = &self.cfg {
            self.outpost_stock = Self::stock_from(&cfg.outpost.stock);
        }
        self.sync_outposts(world_gen);
    }

    /// Builds the outpost trader's small stock from the data entries.
    fn stock_from(entries: &[game::reclaim::DropLoot]) -> Option<TraderStock> {
        let list: Vec<StockEntry> = entries
            .iter()
            .filter(|d| !d.item.is_empty() && d.count > 0)
            .map(|d| StockEntry::new(d.item.clone(), d.count))
            .collect();
        (!list.is_empty()).then(|| TraderStock::from_entries(&list))
    }

    /// Rebuilds the outpost spots from the freed towns (once, and after a liberation).
    pub(super) fn sync_outposts(&mut self, world_gen: &WorldGenerator) {
        let freed = self.state.reclaimed_ids();
        self.outposts = self
            .towns
            .iter()
            .filter(|t| freed.contains(&t.id))
            .map(|t| {
                let at = Vec3::new(t.center.x, world_gen.height(t.center.x, t.center.y), t.center.y);
                (t.id.clone(), at)
            })
            .collect();
    }

    /// The outpost trader's stock, for the shop screen.
    pub fn outpost_stock(&self) -> Option<&TraderStock> {
        self.outpost_stock.as_ref()
    }

    /// Opens the outpost shop: its stock refills and the shop screen sells from it.
    pub fn open_outpost_shop(&mut self) {
        if let Some(stock) = self.outpost_stock.as_mut() {
            stock.fill_all();
        }
        self.shop_at_outpost = true;
    }

    /// Distance to the nearest freed town's outpost trader when within `range`.
    pub fn outpost_trader_near(&self, player: Vec3, range: f32) -> Option<f32> {
        let offset = self.cfg.as_ref()?.outpost.trader_offset_m;
        self.outposts
            .iter()
            .map(|(_, at)| Vec2::new(at.x + offset - player.x, at.z - player.z).length())
            .filter(|d| *d <= range)
            .reduce(f32::min)
    }

    /// Buys one item from the outpost stock (the outpost shop's Buy button).
    pub fn buy_at_outpost(
        &mut self,
        wallet: &mut Wallet,
        bag: &mut Inventory,
        item: &str,
        count: u32,
        buy_rate: f32,
        items: &ItemRegistry,
    ) -> Option<String> {
        let stock = self.outpost_stock.as_mut()?;
        let got = game::buy(wallet, bag, stock, item, count, buy_rate, items);
        Some(if got > 0 { format!("Bought {got} {item}") } else { "Can't buy that".into() })
    }

    /// The nearest waiting supply crate in reach; E opens it into the bag.
    pub fn supply_interact(
        &mut self,
        player: Vec3,
        pressed: bool,
        bag: &mut Inventory,
        range: f32,
    ) -> Option<SupplyPrompt> {
        let (index, distance) = self
            .supplies
            .iter()
            .enumerate()
            .map(|(i, d)| (i, Vec2::new(d.position.x - player.x, d.position.z - player.z).length()))
            .filter(|(_, d)| *d <= range)
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        if !pressed {
            return Some(SupplyPrompt { text: "[E] Open supply crate".into(), distance, opened: false });
        }
        let drop = self.supplies.remove(index);
        for (item, count) in &drop.loot {
            bag.add(item, *count);
        }
        Some(SupplyPrompt { text: format!("Supply crate from {}: loot taken", drop.town), distance, opened: true })
    }

    /// The town circle around `player`, if any.
    pub fn town_at(&self, player: Vec3) -> Option<&TownCircle> {
        self.towns
            .iter()
            .find(|t| t.center.distance(Vec2::new(player.x, player.z)) <= t.radius)
    }

    /// Kills counted in `town`.
    pub fn kills(&self, town: &str) -> u32 {
        self.state.kills(town)
    }

    /// True once `town` is freed.
    pub fn is_reclaimed(&self, town: &str) -> bool {
        self.state.is_reclaimed(town)
    }

    /// The reclaim numbers, once loaded.
    pub fn cfg(&self) -> Option<&ReclaimConfig> {
        self.cfg.as_ref()
    }

    /// Towns freed so far (V10 P3 endings).
    pub fn towns_reclaimed(&self) -> u32 {
        self.towns.iter().filter(|t| self.state.is_reclaimed(&t.id)).count() as u32
    }

    /// Counts one zombie kill for the next step.
    pub fn note_kill(&mut self) {
        self.pending_kills = self.pending_kills.saturating_add(1);
    }

    /// Takes the kills counted since the last step.
    pub fn take_kills(&mut self) -> u32 {
        std::mem::take(&mut self.pending_kills)
    }

    /// The save value stored under `reclaim`.
    pub fn to_save(&self) -> serde_json::Value {
        let mut value = self.state.to_save();
        if !value.is_object() {
            value = serde_json::json!({});
        }
        let supplies: Vec<SavedSupply> = self
            .supplies
            .iter()
            .map(|d| SavedSupply {
                town: d.town.clone(),
                pos: [d.position.x, d.position.y, d.position.z],
                loot: d.loot.clone(),
            })
            .collect();
        if let Some(obj) = value.as_object_mut() {
            obj.insert("supplies".to_string(), serde_json::to_value(supplies).unwrap_or_default());
        }
        value
    }

    /// Restores the saved reclaim state and the waiting supply crates.
    pub fn load_from_save(&mut self, value: &serde_json::Value) {
        self.state.load_save(value);
        self.supplies = value
            .get("supplies")
            .and_then(|v| serde_json::from_value::<Vec<SavedSupply>>(v.clone()).ok())
            .unwrap_or_default()
            .into_iter()
            .map(|s| SupplyDrop {
                town: s.town,
                position: Vec3::new(s.pos[0], s.pos[1], s.pos[2]),
                loot: s.loot,
            })
            .collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supply_crates_survive_save_and_load() {
        let mut play = ReclaimPlay::default();
        play.supplies.push(SupplyDrop {
            town: "Rustville".into(),
            position: Vec3::new(1.0, 2.0, 3.0),
            loot: vec![("canned_beans".into(), 2)],
        });
        let saved = play.to_save();
        let mut back = ReclaimPlay::default();
        back.load_from_save(&saved);
        assert_eq!(back.supplies.len(), 1);
        assert_eq!(back.supplies[0].town, "Rustville");
        assert_eq!(back.supplies[0].position, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(back.supplies[0].loot, vec![("canned_beans".to_string(), 2)]);
    }

    #[test]
    fn an_old_save_without_supplies_starts_empty() {
        let mut play = ReclaimPlay::default();
        play.load_from_save(&serde_json::json!({ "towns": {} }));
        assert!(play.supplies.is_empty());
    }
}
