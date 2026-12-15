//! The per-frame town reclaim step (V10 N6). Kills inside an overrun town count toward freeing
//! it. When its plague nests are gone and enough zombies fell, the town is freed: its threat
//! drops, its map marker turns green and supply drops start. Overrun towns get a red marker.
//! Wired in `app/frame_sim.rs`.

use game::PinColor;
use glam::{Vec2, Vec3};

use super::SupplyDrop;
use crate::app::state::{ActorsState, PlaySide, WorldState};

/// Steps the town reclaim. Wired in `app/frame_sim.rs`.
pub fn step(world: &mut WorldState, actors: &ActorsState, play: &mut PlaySide) {
    let Some(world_gen) = world.world_gen.as_deref() else {
        return;
    };
    play.reclaim.ensure_built(world_gen);
    play.nests.ensure_built(world_gen);
    let kills = play.reclaim.take_kills();
    let Some(cfg) = play.reclaim.cfg().cloned() else {
        return;
    };
    let Some(play_state) = play.play.as_mut() else {
        return;
    };
    let day = play.clock.day;
    let player = Vec2::new(actors.player.x, actors.player.z);

    // Kills and liberation: the town circle the player stands in.
    let here = play.reclaim.towns.iter().find(|t| t.center.distance(player) <= t.radius);
    if let Some(town) = here {
        let (id, name, center) = (town.id.clone(), town.name.clone(), town.center);
        let overrun = play_state.camp.living.is_overrun(&id);
        if overrun && !play.reclaim.state.is_reclaimed(&id) {
            if kills > 0 {
                let total = play.reclaim.state.add_kills(&id, kills);
                play_state.show_toast(format!("{name}: {total}/{} zombies cleared", cfg.kills_needed));
            }
            let nests_left = play.nests.alive_in_town(&id);
            if play.reclaim.state.ready(&id, nests_left, &cfg) {
                play.reclaim.state.liberate(&id, day);
                play_state.camp.living.reclaim_town(&id, cfg.threat_after);
                crate::region_play::link::mark_town_reclaimed(&mut play.region_play, center.x, center.y);
                // The outpost: the safe bed reuses the claim bed at the town centre.
                play.reclaim.sync_outposts(world_gen);
                if let Some(at) = play.reclaim.outposts.iter().find(|(t, _)| t == &id).map(|(_, at)| *at)
                    && play_state.claims.state.at(at, 6.0).is_none() // new: DECISIONS 2026-12-11 (outpost claim spot radius)
                {
                    let _ = play_state.claims.state.add_outpost(at);
                }
                play_state.show_toast(format!(
                    "{name} is reclaimed. A supply drop comes every {} days",
                    cfg.drop_every_days
                ));
            } else if nests_left > 0 && kills > 0 {
                play_state.show_toast(format!("{name}: destroy the plague nest to free it"));
            }
        }
    }

    // Supply drops: a real crate lands at the freed town's outpost.
    for id in play.reclaim.state.due_drops(day, &cfg) {
        let Some(town) = play.reclaim.towns.iter().find(|t| t.id == id) else {
            continue;
        };
        let x = town.center.x + cfg.outpost.crate_offset_m;
        let at = Vec3::new(x, world_gen.height(x, town.center.y), town.center.y);
        let loot = cfg.drop_loot.iter().map(|l| (l.item.clone(), l.count)).collect();
        play.reclaim.supplies.push(SupplyDrop { town: town.name.clone(), position: at, loot });
        play_state.show_toast(format!("Supply drop at {}", town.name));
    }

    // Map markers: red while overrun, green once freed.
    for town in &play.reclaim.towns {
        let overrun = play_state.camp.living.is_overrun(&town.id);
        let freed = play.reclaim.state.is_reclaimed(&town.id);
        let want = if freed {
            Some((PinColor::Green, format!("Freed: {}", town.name)))
        } else if overrun {
            Some((PinColor::Red, format!("Overrun: {}", town.name)))
        } else {
            None
        };
        let current = play.reclaim.marks.get(&town.id).copied();
        if current.map(|c| c.1) == want.as_ref().map(|w| w.0) {
            continue;
        }
        if let Some((pin, _)) = current {
            play_state.map_pins.remove_pin(pin);
            play.reclaim.marks.remove(&town.id);
        }
        if let Some((color, label)) = want {
            let pin = play_state.map_pins.add_pin(town.center, color, &label);
            play.reclaim.marks.insert(town.id.clone(), (pin, color));
        }
    }
}
