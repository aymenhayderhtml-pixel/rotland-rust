//! The roadside event runtime: measures road distance, rolls events and plans their loot, zombies,
//! dogs, raiders or survivors. The caller has the systems that spawn them.

use glam::{Vec2, Vec3};
use game::factions::{FactionState, FactionsConfig};
use game::items::Inventory;
use game::road_events::{
    PendingRoadEvent, RoadEventHit, RoadEventKind, RoadEventsConfig, RoadEventsState,
};
use world::WorldGenerator;

use crate::zombies::Zombies;

/// Half-width of the road in metres: a point this close to a road counts as "on the road".
const ROAD_HALF_M: f32 = 6.0; // new: DECISIONS 2026-12-11 (road shoulder width)
/// Reach (m) of the E prompt at a waiting survivor.
const SURVIVOR_REACH_M: f32 = 4.0; // new: DECISIONS 2026-12-11 (road event interaction reach)
/// Most zombies one event spawns.
const MAX_ZOMBIES: u32 = 12; // new: DECISIONS 2026-12-11 (one event spawns at most 12 zombies)

/// Roadside event state plus the last player position (to measure the distance walked).
pub struct RoadEventsPlay {
    state: RoadEventsState,
    last: Option<Vec3>,
}

/// What one hit does in the world (the caller has the systems to do it).
pub enum HitAction {
    /// Nothing more than the message.
    None,
    /// Items land at `at`.
    Loot { at: Vec3, drops: Vec<(String, u32)> },
    /// A zombie group spawns at `at`.
    Zombies { at: Vec3, kind: String, count: u32 },
    /// A wounded stray dog waits at `at` (adopt with E).
    Dog { at: Vec3, lot: String },
    /// Raiders walk out of cover at `at`.
    Raiders { at: Vec3, count: u32 },
    /// A survivor waits at `at` for food.
    Survivor { at: Vec3, food: String, faction: String, rep: i32, drops: Vec<(String, u32)> },
}

/// One frame's road-event prompt.
pub struct RoadPrompt {
    pub text: String,
    pub distance: f32,
    /// The press was used (E).
    pub consumed: bool,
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

    /// Queues a survivor waiting for food at `at`.
    pub fn queue_survivor(
        &mut self,
        at: Vec3,
        food: String,
        faction: String,
        rep: i32,
        drops: Vec<(String, u32)>,
    ) {
        self.state.push_pending(PendingRoadEvent { position: at, food, faction, rep, drops });
    }

    /// The nearest waiting survivor in reach: its prompt, and E shares one food for reputation
    /// and the thanks items.
    pub fn interact_tick(
        &mut self,
        player: Vec3,
        pressed: bool,
        bag: &mut Inventory,
        factions: &mut FactionState,
        faction_cfg: &FactionsConfig,
    ) -> Option<RoadPrompt> {
        let (index, distance) = self
            .state
            .pending_near(player, SURVIVOR_REACH_M)
            .map(|(i, p)| (i, Vec2::new(p.position.x - player.x, p.position.z - player.z).length()))?;
        let pending = self.state.pending().get(index)?.clone();
        if !pressed {
            return Some(RoadPrompt {
                text: format!("[E] Share food with the survivor ({})", pending.food),
                distance,
                consumed: false,
            });
        }
        if bag.count(&pending.food) == 0 {
            return Some(RoadPrompt {
                text: format!("The survivor asks for {}", pending.food),
                distance,
                consumed: true,
            });
        }
        bag.remove(&pending.food, 1);
        factions.add_rep(&pending.faction, pending.rep, faction_cfg);
        let mut thanks = String::new();
        for (item, count) in &pending.drops {
            bag.add(item, *count);
            if !thanks.is_empty() {
                thanks.push_str(", ");
            }
            thanks.push_str(&format!("{count} {item}"));
        }
        let _ = self.state.resolve_pending(index);
        Some(RoadPrompt {
            text: format!("Shared food: +{} reputation, got {thanks}", pending.rep),
            distance,
            consumed: true,
        })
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

/// Plans one hit: the HUD line and what to spawn. `forward` places things along the road ahead.
pub fn plan_hit(
    hit: &RoadEventHit,
    player: Vec3,
    forward: Vec3,
    spawn_ahead_m: f32,
) -> (String, HitAction) {
    let flat = Vec3::new(forward.x, 0.0, forward.z).try_normalize().unwrap_or(Vec3::NEG_Z);
    let ahead = player + flat * spawn_ahead_m;
    let ev = &hit.event;
    let action = match ev.kind {
        RoadEventKind::Message => HitAction::None,
        RoadEventKind::DropAhead => HitAction::Loot { at: ahead, drops: hit.drops.clone() },
        RoadEventKind::DropAtPlayer => HitAction::Loot { at: player, drops: hit.drops.clone() },
        RoadEventKind::Zombies => HitAction::Zombies {
            at: ahead,
            kind: ev.zombie.clone(),
            count: ev.count.min(MAX_ZOMBIES),
        },
        RoadEventKind::WoundedDog => HitAction::Dog { at: ahead, lot: format!("road_{}", ev.id) },
        RoadEventKind::Raiders => HitAction::Raiders { at: ahead, count: ev.count.max(1) },
        RoadEventKind::Survivor => HitAction::Survivor {
            at: ahead,
            food: ev.food.clone(),
            faction: ev.faction.clone(),
            rep: ev.rep,
            drops: hit.drops.clone(),
        },
    };
    (format!("{}: {}", ev.title, ev.text), action)
}

/// Spawns a zombie group at `at` and makes it chase the player.
pub fn spawn_zombies(
    z: &mut Zombies,
    kind: &str,
    count: u32,
    at: Vec3,
    player: Vec3,
    ground: &dyn Fn(f32, f32) -> f32,
) {
    for i in 0..count {
        let a = i as f32 * 2.4;
        let r = (i as f32).sqrt() * 1.5;
        let p = at + Vec3::new(a.cos() * r, 0.0, a.sin() * r);
        let pt = Vec3::new(p.x, ground(p.x, p.z), p.z);
        if let Some(id) = z.spawn_kind(kind, pt)
            && let Some(zz) = z.list.iter_mut().find(|q| q.id == id)
        {
            zz.brain.alert_chase(player);
        }
    }
}
