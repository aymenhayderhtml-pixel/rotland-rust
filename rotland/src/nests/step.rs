//! The per-frame plague nest step (V10 W4 Z3): build once from the world seed, add the daily town
//! threat, show the seen map marker, hand out the destruction reward and keep a few ambient
//! zombies wandering in around nests near the player.

use glam::Vec3;

use crate::app::state::{ActorsState, PlaySide, WorldState};

/// Steps the plague nests. Wired in `app/frame_sim.rs`.
pub fn step(dt: f32, world: &mut WorldState, actors: &mut ActorsState, play: &mut PlaySide) {
    let Some(world_gen) = world.world_gen.as_deref() else {
        return;
    };
    play.nests.ensure_built(world_gen);
    let player = actors.player;
    let day = play.clock.day.max(0) as u32;
    let pressure = play.nests.daily_pressure(day);
    let seen = play.nests.mark_seen(player);
    let rewards = play.nests.take_rewards();
    if (!pressure.is_empty() || !seen.is_empty() || !rewards.is_empty())
        && let Some(play_state) = play.play.as_mut()
    {
        for (town, delta) in pressure {
            play_state.camp.living.change_threat(&town, delta);
        }
        for (_id, at) in seen {
            play_state.map_pins.add_pin(at, game::PinColor::Red, "Plague Nest");
            play_state.show_toast("A plague nest was marked on the map".to_string());
        }
        let relief = play.nests.threat_relief();
        for reward in rewards {
            play_state.camp.living.change_threat(&reward.town, -relief);
            let at = play
                .nests
                .site_position(&reward.id)
                .unwrap_or(Vec3::new(reward.position.x, 0.0, reward.position.y));
            let mut names: Vec<String> = Vec::new();
            for (item, count) in reward.loot {
                let left = play_state.inventory.add(&item, count);
                if left > 0 {
                    play_state.drop_on_ground(&item, left, at);
                }
                if count > left {
                    names.push(format!("{} {}", count - left, item.replace('_', " ")));
                }
            }
            let extra = if names.is_empty() { String::new() } else { format!(": {}", names.join(", ")) };
            play_state.show_toast(format!("Plague nest destroyed{extra}"));
        }
    }
    if let Some(z) = actors.zombies.as_mut() {
        play.nests.spawn_ambient(dt, player, z, &world.physics);
    }
}
