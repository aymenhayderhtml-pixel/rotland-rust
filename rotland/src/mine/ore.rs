//! Ore rocks in the game (MINE-5): built when the world starts, struck by the pickaxe after a melee
//! swing, drawn as `mine_ore_<ore>` props and saved with the world. The rules are in game_player/src/mining.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use game::ItemRegistry;
use glam::Vec3;
use world::mine::Ore;
use world::WorldGenerator;

use crate::app::state::{PlaySide, WorldState};
use crate::props::{Placed, PropLibrary};

static MISSING_WARNED: AtomicBool = AtomicBool::new(false);
static ITEMS: OnceLock<Option<ItemRegistry>> = OnceLock::new();

/// Builds the ore rocks of the world's mine. None when the world has no mine or data/mine.json is bad.
pub fn build(world_gen: &WorldGenerator) -> Option<game::OreNodes> {
    let placement = world_gen.mine_placement()?;
    let cfg = match game::MiningConfig::from_repo() {
        Ok(c) => c,
        Err(e) => {
            log::warn!("mining: {e}; this world has no ore rocks");
            return None;
        }
    };
    let seed = world_gen.seed();
    let site = &placement.site;
    let spots: Vec<(Ore, Vec3)> = world::mine::ore_spot_positions(&placement.cfg, seed)
        .into_iter()
        .map(|(ore, p)| (ore, site.to_world(p)))
        .collect();
    Some(game::OreNodes::new(&spots, seed as u64, cfg))
}

/// The pickaxe strike after a melee swing: the nearest ore rock in front takes a hit. A broken rock
/// gives its ore to the bag (what does not fit is dropped on the ground) and a toast says what came out.
pub fn strike_ore(swung: Option<(game::WeaponDef, Vec3)>, player_pos: Vec3, world: &mut WorldState, play: &mut PlaySide) {
    let Some((weapon, dir)) = swung else { return };
    let day = play.clock.day.max(0) as u32;
    let Some(ore) = world.ore.as_mut() else { return };
    let Some(hit) = ore.strike(player_pos + Vec3::Y, dir, &weapon.id, day) else { return };
    // new: V3 W0 (a pickaxe hit costs fatigue; numbers in data/fatigue.json)
    if let Some(play_state) = play.play.as_mut() {
        let per_hit = play_state.fatigue.cfg.per_mine_hit;
        play_state.fatigue.add_work(per_hit);
    }
    let Some((item, count)) = hit.yielded else { return };
    let rock_at = ore.nodes().iter().find(|n| n.id == hit.node_id).map(|n| n.position);
    let Some(play_state) = play.play.as_mut() else { return };
    let left = play_state.inventory.add(&item, count);
    if left > 0 {
        play_state.drop_on_ground(&item, left, rock_at.unwrap_or(player_pos));
    }
    let name = item_name(&item);
    play_state.show_toast(format!("+{} {name}", count - left));
}

/// The display name of an item from data/items.json (the id when unknown).
fn item_name(id: &str) -> String {
    let items = ITEMS.get_or_init(|| ItemRegistry::from_repo().ok());
    items
        .as_ref()
        .and_then(|r| r.get(id))
        .map_or_else(|| id.to_string(), |d| d.name.clone())
}

/// The model key of an ore in the pack: `mine_ore_<key>` (standing) or `mine_ore_<key>_broken`.
fn model_key(ore: Ore) -> &'static str {
    game::ore_key(ore)
}

/// The ore rocks as placed props for this frame. A standing rock draws `mine_ore_<ore>`, a broken one
/// `mine_ore_<ore>_broken` when that model exists. A model missing from the pack draws nothing (logged once).
pub fn placed(
    ore: &game::OreNodes, day: u32, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary,
) -> Vec<Placed> {
    let mut out = Vec::new();
    for node in ore.nodes() {
        let base = format!("mine_ore_{}", model_key(node.ore));
        let id = if ore.is_broken(node, day) { format!("{base}_broken") } else { base };
        match library.get(device, pack, &id, false) {
            Some(slot) => out.push(library.place(slot, node.position, 0.0, 1.0)),
            None => {
                if !MISSING_WARNED.swap(true, Ordering::Relaxed) {
                    log::warn!("mining: model {id} is not in the pack; that ore rock is not drawn");
                }
            }
        }
    }
    out
}
