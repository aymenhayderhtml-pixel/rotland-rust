//! The roadside event runtime: measures road distance, rolls events and spawns their loot or zombies.

use glam::Vec3;
use game::road_events::{RoadEventHit, RoadEventKind, RoadEventsConfig, RoadEventsState};
use physics::PhysicsWorld;
use world::WorldGenerator;

use crate::zombies::Zombies;

/// Half-width of the road in metres: a point this close to a road counts as "on the road".
const ROAD_HALF_M: f32 = 6.0; // new: DECISIONS 2026-12-11 (road shoulder width)

/// Roadside event state plus the last player position (to measure the distance walked).
pub struct RoadEventsPlay {
    state: RoadEventsState,
    last: Option<Vec3>,
}

impl RoadEventsPlay {
    /// Loads data/road_events.json and starts a fresh roll for `seed`.
    pub fn new(seed: i32) -> Self {
        let cfg = RoadEventsConfig::from_repo().unwrap_or_else(|e| {
            log::warn!("data/road_events.json not loaded, no roadside events: {e}");
            RoadEventsConfig { distance_per_roll_m: 1.0e9, ..Default::default() }
        });
        Self { state: RoadEventsState::new(cfg, seed as u64), last: None }
    }

    /// How far ahead along the road drops and zombies appear.
    pub fn spawn_ahead_m(&self) -> f32 {
        self.state.config().spawn_ahead_m
    }

    /// Once a frame: adds the distance walked when the player is on a road, and returns the
    /// events that fired.
    pub fn step(&mut self, player: Vec3, world: Option<&WorldGenerator>) -> Vec<RoadEventHit> {
        let last = self.last.replace(player);
        let Some(last) = last else { return Vec::new() };
        let on_road = world.is_some_and(|wg| {
            wg.roads()
                .distance_to_road(glam::Vec2::new(player.x, player.z))
                .is_some_and(|(d, _)| d <= ROAD_HALF_M)
        });
        if !on_road {
            return Vec::new();
        }
        let metres = Vec3::new(player.x - last.x, 0.0, player.z - last.z).length();
        self.state.add_road_distance(metres)
    }

    /// The save value for `systems.extra["road_events"]`.
    pub fn to_save(&self) -> serde_json::Value {
        self.state.to_save()
    }

    /// Reads a saved value back (old saves keep the fresh roll).
    pub fn restore_save(&mut self, value: &serde_json::Value) {
        if let Err(e) = self.state.from_save(value) {
            log::warn!("road events not loaded: {e}");
        }
    }
}

/// Spawns what one hit asks for: loot drops ahead or at the player, or a zombie group ahead.
/// Returns the HUD line to show. The HUD line uses the global notice (`hud.notify`).
pub fn apply_hit(
    hit: &RoadEventHit,
    player: Vec3,
    forward: Vec3,
    spawn_ahead_m: f32,
    physics: &PhysicsWorld,
    items: &mut game::WorldItems,
    zombies: Option<&mut Zombies>,
) -> String {
    let flat = Vec3::new(forward.x, 0.0, forward.z).try_normalize().unwrap_or(Vec3::NEG_Z);
    let ahead = player + flat * spawn_ahead_m;
    let ground = |p: Vec3| {
        let y = physics.ground_height(p.x, p.z).unwrap_or(p.y);
        Vec3::new(p.x, y + 0.1, p.z)
    };
    let ev = &hit.event;
    match ev.kind {
        RoadEventKind::Message => {}
        RoadEventKind::DropAhead | RoadEventKind::DropAtPlayer => {
            let at = if ev.kind == RoadEventKind::DropAhead { ground(ahead) } else { player };
            for (item, count) in &hit.drops {
                items.add(item.clone(), *count, at);
            }
        }
        RoadEventKind::Zombies => {
            if let Some(z) = zombies {
                let n = ev.count.min(12);
                for i in 0..n {
                    let a = i as f32 * 2.4;
                    let r = (i as f32).sqrt() * 1.5;
                    let pt = ahead + Vec3::new(a.cos() * r, 0.0, a.sin() * r);
                    if let Some(id) = z.spawn_kind(&ev.zombie, ground(pt))
                        && let Some(zz) = z.list.iter_mut().find(|q| q.id == id)
                    {
                        zz.brain.alert_chase(player);
                    }
                }
            }
        }
    }
    format!("{}: {}", ev.title, ev.text)
}
