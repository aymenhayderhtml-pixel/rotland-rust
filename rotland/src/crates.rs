//! Loot crates and world items: placement and player interaction.
//!
//! Port of scripts/World/LootCrate.cs, scripts/Items/WorldItem.cs, and scripts/Player/PlayerInteractor.cs.

use glam::{Mat4, Vec3};
use world::LootSpot;

use game::{
    Inventory, ItemCategory, ItemRegistry, ItemStack, LootRoller, LootState, LootTableRegistry, WorldItem,
    WorldItems,
};


/// Model name for loot crates in the asset pack.
pub const CRATE_MODEL: &str = "crate_loot";

/// Prefix of the main story note spots (V10 P3 RB): `mq:<note id>`.
pub const STORY_CRATE_PREFIX: &str = "mq:";

/// The note id of a story spot, if `crate_id` is one.
pub fn story_note_id(crate_id: &str) -> Option<&str> {
    crate_id.strip_prefix(STORY_CRATE_PREFIX)
}

/// Model id to draw for `spot`: `spot.model` when set, `CRATE_MODEL` when `None`, or `None` when `Some("")`.
pub fn crate_model(spot: &LootSpot) -> Option<&str> {
    match spot.model.as_deref() {
        Some("") => None,
        Some(m) => Some(m),
        None => Some(CRATE_MODEL),
    }
}

/// Loot table to roll for `spot`: `spot.table` when set and present, else the biome table.
pub fn crate_table<'a>(spot: &LootSpot, loot_tables: &'a LootTableRegistry) -> &'a game::LootTableData {
    spot.table
        .as_deref()
        .and_then(|name| loot_tables.get(name))
        .unwrap_or_else(|| loot_tables.for_biome(spot.biome))
}

/// Maximum reach distance in meters from player to interactable (scripts/Player/PlayerInteractor.cs:16).
pub const INTERACT_RANGE: f32 = 2.5;

/// Half-cone angle in degrees for interaction targeting (scripts/Player/PlayerInteractor.cs:18).
pub const HALF_CONE_DEGREES: f32 = 35.0;


/// Distance beside the crate where non-fitting items drop (scripts/World/LootCrate.cs:21).
pub const DROP_DISTANCE: f32 = 0.9;

/// Half a world item box height, so the dropped box sits on the ground (scripts/World/LootCrate.cs:23).
pub const DROP_LIFT: f32 = 0.125;

pub const SEARCH_CRATE_PROMPT: &str = "[E] Search crate";
pub const EMPTY_CRATE_PROMPT: &str = "Empty crate";

/// Result of player interaction with a crate or world item.
#[derive(Clone, Debug, PartialEq)]
pub enum InteractResult {
    None,
    OpenedCrate {
        crate_id: String,
        items: Vec<ItemStack>,
        cash: i32,
        leftovers: Vec<ItemStack>,
        toast: String,
    },
    PickedUpItem {
        item_id: String,
        count: u32,
        leftover: u32,
        toast: Option<String>,
    },
}

/// Identifies an interactable in reach of the player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InteractTarget<'a> {
    Crate(&'a LootSpot),
    WorldItem(usize, &'a WorldItem),
}



/// Prompt text for a crate HUD interaction.
pub fn crate_prompt(looted: bool) -> &'static str {
    if looted {
        EMPTY_CRATE_PROMPT
    } else {
        SEARCH_CRATE_PROMPT
    }
}


/// Prompt text for picking up a world item.
pub fn world_item_prompt(item_name: &str, count: u32) -> String {
    format!("[E] Pick up {item_name} \u{00D7}{count}")
}

/// Finds the best interactable target in front of the player within cone and range.
pub fn find_target<'a>(
    player_pos: Vec3,
    facing: Vec3,
    crates: &'a [LootSpot],
    world_items: &'a WorldItems,
) -> Option<InteractTarget<'a>> {
    let forward = Vec3::new(facing.x, 0.0, facing.z);
    let forward_len2 = forward.length_squared();
    if forward_len2 < 0.0001 {
        return None;
    }
    let forward = forward / forward_len2.sqrt();
    let range2 = INTERACT_RANGE * INTERACT_RANGE;

    let mut best_target: Option<InteractTarget<'a>> = None;
    let mut best_angle = f32::MAX;

    for spot in crates {
        let to_target = spot.position - player_pos;
        if to_target.length_squared() > range2 {
            continue;
        }
        let flat_to_target = Vec3::new(to_target.x, 0.0, to_target.z);
        if flat_to_target.dot(forward) < 0.0 {
            continue;
        }
        let flat_len2 = flat_to_target.length_squared();
        let angle = if flat_len2 < 0.0001 {
            0.0
        } else {
            let cos_angle = (flat_to_target.dot(forward) / flat_len2.sqrt()).clamp(-1.0, 1.0);
            cos_angle.acos().to_degrees()
        };
        if angle <= HALF_CONE_DEGREES && angle < best_angle {
            best_angle = angle;
            best_target = Some(InteractTarget::Crate(spot));
        }
    }

    for (index, item) in world_items.items().iter().enumerate() {
        let to_target = item.position - player_pos;
        if to_target.length_squared() > range2 {
            continue;
        }
        let flat_to_target = Vec3::new(to_target.x, 0.0, to_target.z);
        if flat_to_target.dot(forward) < 0.0 {
            continue;
        }
        let flat_len2 = flat_to_target.length_squared();
        let angle = if flat_len2 < 0.0001 {
            0.0
        } else {
            let cos_angle = (flat_to_target.dot(forward) / flat_len2.sqrt()).clamp(-1.0, 1.0);
            cos_angle.acos().to_degrees()
        };
        if angle <= HALF_CONE_DEGREES && angle < best_angle {
            best_angle = angle;
            best_target = Some(InteractTarget::WorldItem(index, item));
        }
    }

    best_target
}

/// Prompt text for the best interactable in front of the player, or None if nothing in reach.
pub fn interact_prompt(
    player_pos: Vec3,
    facing: Vec3,
    crates: &[LootSpot],
    world_items: &WorldItems,
    loot_state: &LootState,
    items: Option<&ItemRegistry>,
) -> Option<String> {
    match find_target(player_pos, facing, crates, world_items) {
        None => None,
        Some(InteractTarget::Crate(spot)) => {
            // V10 P3 RB: a story note is read, not searched.
            if let Some(note_id) = story_note_id(&spot.crate_id) {
                let name = items
                    .and_then(|reg| reg.get(note_id))
                    .map(|def| def.name.as_str())
                    .unwrap_or(note_id);
                return Some(format!("[E] Read {name}"));
            }
            Some(crate_prompt(loot_state.is_looted(&spot.crate_id)).to_string())
        }
        Some(InteractTarget::WorldItem(_, item)) => {
            let name = items
                .and_then(|reg| reg.get(&item.item_id))
                .map(|def| def.name.as_str())
                .unwrap_or(item.item_id.as_str());
            Some(world_item_prompt(name, item.count))
        }
    }
}

/// Opens the nearest unlooted crate or picks up the nearest world item in reach.
#[allow(clippy::too_many_arguments)]
pub fn interact(
    player_pos: Vec3,
    facing: Vec3,
    inventory: &mut Inventory,
    loot_state: &mut LootState,
    crates: &[LootSpot],
    world_items: &mut WorldItems,
    world_seed: i32,
    loot_tables: &LootTableRegistry,
    items: &ItemRegistry,
    loot_multiplier: f32,
    fuel_loot_mult: f32,
    fresh_food_chance: f32,
) -> InteractResult {
    // Copy what is needed out of the target first, so the world item list can be changed below
    enum Picked {
        Crate(LootSpot),
        Item(usize, String, u32),
    }
    let picked = match find_target(player_pos, facing, crates, world_items) {
        None => return InteractResult::None,
        Some(InteractTarget::Crate(spot)) => Picked::Crate(spot.clone()),
        Some(InteractTarget::WorldItem(index, item)) => Picked::Item(index, item.item_id.clone(), item.count),
    };

    match picked {
        Picked::Crate(spot) => {
            // V10 P3 RB: a story note goes to the bag like an item (the main quest reads it).
            if let Some(note_id) = story_note_id(&spot.crate_id) {
                if loot_state.is_looted(&spot.crate_id) {
                    return InteractResult::None;
                }
                let note_id = note_id.to_string();
                let leftover = inventory.add_with_registry(&note_id, 1, items);
                if leftover > 0 {
                    return InteractResult::PickedUpItem {
                        item_id: note_id,
                        count: 0,
                        leftover,
                        toast: Some("Backpack full".to_string()),
                    };
                }
                loot_state.mark_looted(&spot.crate_id);
                return InteractResult::PickedUpItem { item_id: note_id, count: 1, leftover: 0, toast: None };
            }
            if loot_state.is_looted(&spot.crate_id) {
                return InteractResult::None;
            }
            loot_state.mark_looted(&spot.crate_id);

            let table = crate_table(&spot, loot_tables);
            let rolled = LootRoller::roll(table, world_seed, &spot.crate_id, loot_multiplier);
            // V10 W6 W5: during a fuel drought a crate holds less fuel.
            let rolled: Vec<ItemStack> = rolled
                .into_iter()
                .filter_map(|mut stack| {
                    let fuel = items
                        .get(&stack.item_id)
                        .is_some_and(|d| d.category == ItemCategory::Fuel);
                    if fuel {
                        stack.count = ((stack.count as f32) * fuel_loot_mult).floor() as u32;
                    }
                    // V10 W7: as the world ages, less fresh food is left in loot
                    let perishable = items.get(&stack.item_id).is_some_and(|d| d.is_perishable());
                    if perishable && game::world_aging::pos_hash(spot.position.x, spot.position.z, world_seed as u32, 9) >= fresh_food_chance {
                        stack.count = 0;
                    }
                    (stack.count > 0).then_some(stack)
                })
                .collect();
            let dollars = LootRoller::roll_cash(table, world_seed, &spot.crate_id);

            let mut parts = Vec::new();
            let mut leftovers = Vec::new();

            // Right-hand vector of the crate (GlobalBasis.X in Godot)
            let basis_x = Mat4::from_rotation_y(spot.yaw).transform_vector3(Vec3::X);
            let drop_pos = spot.position + basis_x * DROP_DISTANCE + Vec3::Y * DROP_LIFT;

            for stack in rolled.iter() {
                let not_fitting = inventory.add_with_registry(&stack.item_id, stack.count, items);
                if not_fitting > 0 {
                    world_items.add(&stack.item_id, not_fitting, drop_pos);
                    leftovers.push(ItemStack::new(&stack.item_id, not_fitting));
                }
                let name = items
                    .get(&stack.item_id)
                    .map(|d| d.name.as_str())
                    .unwrap_or(stack.item_id.as_str());
                if stack.count > 1 {
                    parts.push(format!("{name} \u{00D7}{}", stack.count));
                } else {
                    parts.push(name.to_string());
                }
            }

            if dollars > 0 {
                parts.push(format!("${dollars}"));
            }

            let text = format!("Found: {}", parts.join(", "));
            let toast = if !leftovers.is_empty() {
                format!("{text} (backpack full, rest on the ground)")
            } else {
                text
            };

            InteractResult::OpenedCrate {
                crate_id: spot.crate_id.clone(),
                items: rolled,
                cash: dollars,
                leftovers,
                toast,
            }
        }
        Picked::Item(index, item_id, count) => {
            let not_fitting = inventory.add_with_registry(&item_id, count, items);
            let picked = count - not_fitting;

            if not_fitting == 0 {
                world_items.remove(index);
            } else if let Some(target_item) = world_items.get_mut(index) {
                target_item.count = not_fitting;
            }

            let toast = if picked == 0 {
                Some("Backpack full".to_string())
            } else {
                None
            };

            InteractResult::PickedUpItem {
                item_id,
                count: picked,
                leftover: not_fitting,
                toast,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::BiomeId;

    #[test]
    fn crate_model_and_table_respect_overrides() {
        let mut spot = LootSpot::new("c1", Vec3::ZERO, 0.0, BiomeId::Plains);
        assert_eq!(crate_model(&spot), Some(CRATE_MODEL));
        spot.model = Some("army_crate".into());
        assert_eq!(crate_model(&spot), Some("army_crate"));
        spot.model = Some(String::new());
        assert_eq!(crate_model(&spot), None);

        let reg = LootTableRegistry::from_repo().expect("loot_tables.json must load");
        assert_eq!(crate_table(&spot, &reg), reg.for_biome(BiomeId::Plains));
        spot.table = Some("metro_army".into());
        assert_eq!(crate_table(&spot, &reg), reg.get("metro_army").unwrap());
    }

    #[test]
    fn a_story_note_is_read_not_searched() {
        let loot_tables = LootTableRegistry::from_repo().expect("loot_tables.json");
        let items = ItemRegistry::from_repo().expect("items.json");
        let mut inv = Inventory::default();
        let mut loot_state = LootState::default();
        let mut world_items = WorldItems::default();
        let spot = LootSpot::new("mq:mq_hosp_1", Vec3::ZERO, 0.0, BiomeId::Plains);
        let player = Vec3::new(0.0, 0.0, 1.5);
        let facing = Vec3::new(0.0, 0.0, -1.0);
        let res = interact(
            player, facing, &mut inv, &mut loot_state, std::slice::from_ref(&spot), &mut world_items,
            42, &loot_tables, &items, 1.0, 1.0, 1.0,
        );
        match res {
            InteractResult::PickedUpItem { item_id, count, .. } => {
                assert_eq!(item_id, "mq_hosp_1");
                assert_eq!(count, 1);
            }
            other => panic!("expected PickedUpItem, got {other:?}"),
        }
        assert!(loot_state.is_looted(&spot.crate_id));
        let prompt = interact_prompt(player, facing, &[spot], &world_items, &loot_state, Some(&items));
        assert_eq!(prompt.as_deref(), Some("[E] Read Admission sheet"));
    }

    #[test]
    fn house_small_interior_container_can_be_looted() {
        let wgen = world::WorldGenerator::from_data_dir(42, paths::repo_path("data"))
            .expect("WorldGenerator::from_data_dir");
        let poi = world::PoiInstance::new("test_house_1", "house_small", Vec3::new(0.0, 1.0, 0.0), 0.0);
        let spots = world::house_interiors::loot_for_pois(&wgen, &[poi]);
        assert!(!spots.is_empty(), "house_small must have interior loot spots");

        let target = &spots[0];
        let player_pos = target.position + Vec3::new(0.8, 0.0, 0.0);
        let facing = (target.position - player_pos).normalize();

        let mut inv = Inventory::default();
        let mut loot_state = LootState::default();
        let mut world_items = WorldItems::default();
        let loot_tables = LootTableRegistry::from_repo().expect("loot_tables.json");
        let items = ItemRegistry::from_repo().expect("items.json");

        let res = interact(
            player_pos,
            facing,
            &mut inv,
            &mut loot_state,
            &spots,
            &mut world_items,
            42,
            &loot_tables,
            &items,
            1.0,
            1.0,
            1.0,
        );
        match res {
            InteractResult::OpenedCrate { crate_id, items: rolled, .. } => {
                assert_eq!(crate_id, target.crate_id);
                assert!(!rolled.is_empty(), "house loot roll should yield items");
                assert!(loot_state.is_looted(&target.crate_id));
            }
            other => panic!("expected OpenedCrate, got {other:?}"),
        }
    }
}
