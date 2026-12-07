//! Hint context updates for the camp frame.

use super::super::frame_ui::fill_keys;
use super::super::state::{ActorsState, PlaySide, WorldState};

pub(super) fn update_hints(
    dt: f32,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    menu_open: bool,
    alive: bool,
) {
    if let (Some(play_state), Some(z)) = (play.play.as_mut(), actors.zombies.as_mut()) {
        // Tips for new players: what is near and what the player has (Godot HintTriggers)
        if let Some(hints) = play_state.hints.as_mut() {
            let at = actors.player;
            play.hint_ctx.nearest_zombie_dist = z
                .list
                .iter()
                .filter(|q| !q.health.is_dead())
                .map(|q| q.position.distance(at))
                .reduce(f32::min);
            play.hint_ctx.nearest_crate_dist = world.streamer.as_ref().and_then(|s| {
                s.chunks
                    .values()
                    .flat_map(|c| c.crates.iter())
                    .map(|c| c.position.distance(at))
                    .reduce(f32::min)
            });
            play.hint_ctx.nearest_board_dist = None;
            for val in play.hint_ctx.npc_distances.values_mut() {
                *val = f32::MAX;
            }
            if let Some(c) = &actors.camp_npcs {
                for n in c.director.fixed_npcs() {
                    let d = n.position.distance(at);
                    if n.role.starts_with("bounty") {
                        play.hint_ctx.nearest_board_dist =
                            Some(play.hint_ctx.nearest_board_dist.map_or(d, |b: f32| b.min(d)));
                    }
                    if let Some(e) = play.hint_ctx.npc_distances.get_mut(&n.role) {
                        *e = (*e).min(d);
                    } else {
                        play.hint_ctx.npc_distances.insert(n.role.clone(), d);
                    }
                }
            }
            if let Some(v) = play.hint_ctx.needs.get_mut("food") {
                *v = play_state.hunger.current();
            } else {
                play.hint_ctx.needs.insert("food".into(), play_state.hunger.current());
            }
            if let Some(v) = play.hint_ctx.needs.get_mut("water") {
                *v = play_state.thirst.current();
            } else {
                play.hint_ctx.needs.insert("water".into(), play_state.thirst.current());
            }
            play.hint_ctx.hour = play.hour;
            play.hint_ctx.bag_weight_ratio = Some(
                play_state.inventory.total_weight() / play_state.inventory.max_weight().max(1.0),
            );

            // Rebuild inventory items only when inventory changes (fingerprint / hash check)
            let mut inv_hasher = std::hash::DefaultHasher::new();
            use std::hash::{Hash, Hasher};
            for (i, slot) in play_state.inventory.slots().iter().enumerate() {
                if let Some(stack) = slot {
                    i.hash(&mut inv_hasher);
                    stack.item_id.hash(&mut inv_hasher);
                    stack.count.hash(&mut inv_hasher);
                }
            }
            let inv_hash = inv_hasher.finish();
            if inv_hash != play.hint_inventory_hash {
                play.hint_inventory_hash = inv_hash;
                play.hint_ctx.inventory_items.clear();
                for slot in play_state.inventory.slots().iter().flatten() {
                    play.hint_ctx.inventory_items.insert(slot.item_id.clone());
                }
            }

            play.hint_ctx.is_menu_open = menu_open;
            play.hint_ctx.is_dead = !alive;
            if let Some(g) = world.world_gen.as_ref() {
                let p2 = glam::Vec2::new(at.x, at.z);
                // new: DECISIONS 2026-11-25 (12 m trailhead hint radius -> 144 m^2)
                if g.roads().trailheads().iter().any(|&th| th.distance_squared(p2) <= 144.0) {
                    hints.request("trailhead");
                }
                if g.town_at(at.x, at.z).is_some() {
                    hints.request("town");
                }
                let safe_bonus = play_state.camp.effects().safe_zone_half_bonus;
                hints.on_safe_zone_changed(
                    g.settlements()
                        .iter()
                        .any(|s| s.contains(at, safe_bonus, g.config())),
                );
            }
            if play_state.picked_up {
                hints.on_event("item_picked");
            }
            if let Some(h) = hints.tick(dt, &play.hint_ctx) {
                if play.active_hint_id.as_deref() != Some(&h.id) {
                    play.active_hint_id = Some(h.id.clone());
                    play.hint_text = Some(fill_keys(&h.text));
                }
            } else {
                play.active_hint_id = None;
                play.hint_text = None;
            }
        }
    }
}
