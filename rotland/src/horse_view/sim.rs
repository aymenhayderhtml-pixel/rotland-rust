//! Wild horse herds without the GPU (R51-06a): spot sync, herd steps, clip clocks and the list of
//! horses to draw. Pure logic, so the tests need no window.

use std::collections::{HashMap, HashSet};

use game::guns_fire::GunTarget;
use game::items::Inventory;
use game::horse_herds::{HerdStepConfig, HorseHerds};
use game::horses::bags::SaddlebagConfig;
use game::horses::care::{CareConfig, HorseCare};
use game::horses::danger::{DangerConfig, HorseEvent, HorseHealth};
use game::horses::ride::{RideConfig, RideState};
use game::horses::{HorseCoat, HorseConfig, HorseMode, TamedHorse};
use crate::horse_ride::RidePhase;
use crate::horse_ride::picture::RidePicture;
use crate::horse_tame_play::TameSession;
use game::melee::MeleeTarget;
use game::zombie::Noise;
use glam::{Vec2, Vec3};
use physics::{CharacterMover, PhysicsWorld};
use world::HerdSpot;

use super::FIRST_HORSE_ID;
use crate::horse_tame_play::follow::horse_mover as horse_body;
use super::clips::phase_of;
use super::hit::{horse_gun_targets, horse_melee_target};

/// Rebuild the spot list after the player has moved this far.
// new: DECISIONS 2026-12-01 (spot refresh distance from the R51-06a brief)
pub const SPOT_REFRESH_M: f32 = 25.0;

/// The player's state that scares horses.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerHorseState {
    pub crouch: bool,
    pub sprint: bool,
    pub speed: f32,
}

/// One horse to draw this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawHorse {
    /// Stable id: the horse's id (wild), `TAMED_KEY`, or a showcase key.
    pub key: u64,
    pub model: &'static str,
    pub position: Vec3,
    pub yaw: f32,
    pub clip: String,
    /// Seconds the current clip has played.
    pub clock: f32,
    /// 0..1 start point in a looping clip.
    pub phase: f32,
}

/// Draw key of the tamed horse (wild horse ids start at `FIRST_HORSE_ID`, far below this).
pub const TAMED_KEY: u64 = u64::MAX;
/// Draw keys of the showcase horses: `SHOWCASE_KEY - index`.
pub const SHOWCASE_KEY: u64 = u64::MAX - 1;

/// The herds and everything the view needs, minus the GPU parts.
pub struct HorseSim {
    pub config: HorseConfig,
    pub herds: HorseHerds,
    /// The tamed horse (R51-06b). Its `id` is its wild uid, so its pose phase stays the same.
    pub tamed: Option<TamedHorse>,
    /// Fed, saddle and name of the tamed horse (R52-06). Saved with the horse.
    pub care: HorseCare,
    /// The saddlebags (R61-08): a store the trunk screen shows. Saved under `bags` in the horse save.
    pub bags: Inventory,
    /// Seconds until the H whistle can be used again (R52-08). Counts down in `tick_care`.
    pub whistle_cooldown: f32,
    /// Seconds into saddling the horse (R52-10). The saddle goes on when it reaches `saddleSeconds`.
    pub saddling: Option<f32>,
    /// A gallop was refused for hunger this frame (R52-10). The ride shows its toast, then clears it.
    pub hungry_gallop_refused: bool,
    /// The "hungry, no gallop" toast was shown in this hungry spell (R52-10). Resets when fed is back up.
    pub hungry_toasted: bool,
    /// Care numbers (`data/horse_care.json`): hunger stops a gallop (R52-07a).
    pub care_cfg: CareConfig,
    /// Gait and stamina of the ridden horse, and the riding numbers (`data/horse_ride.json`) (R52-07a).
    pub ride: RideState,
    pub ride_cfg: RideConfig,
    /// The mount or dismount in progress (`Off` when the rider is steady).
    pub ride_phase: RidePhase,
    /// Test only (R52-07b): a held gait and camera side for the ride pictures. `None` in the game.
    pub ride_picture: Option<RidePicture>,
    /// Health, flee and death of the tamed horse, and its numbers (`data/horse_danger.json`) (R53).
    pub danger: HorseHealth,
    pub danger_cfg: DangerConfig,
    /// R59-10: the mode the tamed horse had when the pen wiring sent it to the stable (runtime only, not saved).
    pub pen_return: Option<HorseMode>,
    /// Health events of this frame; the notice code reads and clears them (R53).
    pub danger_events: Vec<HorseEvent>,
    /// The horse threw its rider and the game has not handled it yet (R53).
    pub throw_pending: bool,
    /// No zombie is near enough to keep the horse fleeing (R53).
    pub zombie_clear: bool,
    /// Seconds until a thrown rider can move again (R53).
    pub getup_s: f32,
    /// Wild uids of tamed horses: never spawned wild again.
    pub tamed_wild_ids: HashSet<u64>,
    /// The `herd_uid`s scared by the last `step` (06b calls `scare` for their horses).
    pub last_scared: Vec<u64>,
    /// Taming progress per wild horse, and the scripted `--horse=tame` run (R51-06b).
    pub tame: TameSession,
    /// Gunshot noises this frame (a subset of `noises`), and wild horses hit this frame.
    pub shots: Vec<(Vec3, f32)>,
    pub hits: Vec<u64>,
    /// Clip shown instead of the herd's own clip (a horse that is eating shows `graze`).
    pub clip_override: HashMap<u64, &'static str>,
    /// The clip the tamed horse shows (its gait clip, or `idle` when it is still).
    pub tamed_draw_clip: String,
    /// Catch-up teleports of the tamed horse so far (the coming-home test counts them).
    pub tame_teleports: u32,
    /// Calls of the tamed horse's walk step (`follow::step_tamed`), so the ride test can count 0 while mounted.
    pub tamed_steps: u32,
    pub(crate) noises: Vec<(Vec3, f32)>,
    pub(crate) clocks: HashMap<u64, (String, f32)>,
    pub(crate) tamed_clock: (String, f32),
    showcase: Vec<DrawHorse>,
    time: f32,
    refreshed_at: Option<Vec2>,
}

impl HorseSim {
    pub fn new(config: HorseConfig, step: HerdStepConfig) -> Self {
        let mut herds = HorseHerds::new(step);
        herds.set_first_id(FIRST_HORSE_ID);
        let care_cfg = CareConfig::default();
        let bags_cfg = SaddlebagConfig::from_care(&care_cfg);
        Self {
            config,
            herds,
            tamed: None,
            care: HorseCare::default(),
            bags: Inventory::with_capacity(bags_cfg.slots, bags_cfg.max_weight),
            whistle_cooldown: 0.0,
            saddling: None,
            hungry_gallop_refused: false,
            hungry_toasted: false,
            care_cfg,
            ride: RideState::default(),
            ride_cfg: RideConfig::default(),
            ride_phase: RidePhase::Off,
            ride_picture: None,
            danger: HorseHealth::new(&DangerConfig::default()),
            danger_cfg: DangerConfig::default(),
            pen_return: None,
            danger_events: Vec::new(),
            throw_pending: false,
            zombie_clear: true,
            getup_s: 0.0,
            tamed_wild_ids: HashSet::new(),
            last_scared: Vec::new(),
            tame: TameSession::default(),
            shots: Vec::new(),
            hits: Vec::new(),
            clip_override: HashMap::new(),
            tamed_draw_clip: "idle".to_string(),
            tame_teleports: 0,
            tamed_steps: 0,
            noises: Vec::new(),
            clocks: HashMap::new(),
            tamed_clock: (String::new(), 0.0),
            showcase: Vec::new(),
            time: 0.0,
            refreshed_at: None,
        }
    }

    /// The noises the horses hear this frame: the combat noises plus the zombie-list noises (car and
    /// boat engines, screams). Call it where the zombies take that list, so each noise counts once.
    pub fn begin_noises(&mut self, combat: &[(Vec3, f32)], screams: &[Noise]) {
        self.noises.clear();
        self.noises.extend_from_slice(combat);
        self.noises.extend(screams.iter().map(|n| (n.position, n.radius)));
    }

    /// Sets the saddlebag weight limit for a breed's carry multiplier (V10 V7). The slot count stays
    /// the care config's, so a saved bag never loses slots.
    pub fn apply_breed_carry(&mut self, carry_mul: f32) {
        let cfg = SaddlebagConfig::from_care(&self.care_cfg);
        self.bags.set_max_weight(cfg.max_weight * carry_mul);
    }

    /// Forces the next `needs_refresh` to be true (after a teleport or a load).
    pub fn reset_spots(&mut self) {
        self.refreshed_at = None;
    }

    pub fn needs_refresh(&self, player: Vec3) -> bool {
        self.refreshed_at
            .is_none_or(|p| p.distance(Vec2::new(player.x, player.z)) >= SPOT_REFRESH_M)
    }

    /// Syncs the herds with the spots near the player. Tamed wild uids are skipped.
    pub fn refresh(&mut self, spots: &[HerdSpot], player: Vec3) {
        self.refreshed_at = Some(Vec2::new(player.x, player.z));
        self.herds.sync_spots(spots, &self.tamed_wild_ids, player);
    }

    /// Steps the herds one frame without any solid props (no physics world). Used by the tests;
    /// the game steps with `step_in_world`.
    pub fn step(
        &mut self,
        dt: f32,
        player: Vec3,
        pc: PlayerHorseState,
        ground: &dyn Fn(f32, f32) -> f32,
        blocked: &dyn Fn(f32, f32) -> bool,
    ) {
        self.step_in_world(dt, player, pc, ground, blocked, &PhysicsWorld::new(), &horse_body());
    }

    /// Steps the herds one frame: wild horses are stopped by the solids of `physics` (R52-05).
    #[allow(clippy::too_many_arguments)]
    pub fn step_in_world(
        &mut self,
        dt: f32,
        player: Vec3,
        pc: PlayerHorseState,
        ground: &dyn Fn(f32, f32) -> f32,
        blocked: &dyn Fn(f32, f32) -> bool,
        physics: &PhysicsWorld,
        body: &CharacterMover,
    ) {
        self.time += dt;
        self.last_scared = self.herds.step_herds(
            dt, player, pc.crouch, pc.sprint, pc.speed, &self.noises, ground, blocked, physics, body,
        );
        self.advance_clocks(dt);
    }

    /// The clip a wild horse shows: the eating override, else the herd's own clip.
    pub fn drawn_wild_clip(&self, id: u64, herd_clip: &str) -> String {
        self.clip_override.get(&id).map_or_else(|| herd_clip.to_string(), |c| c.to_string())
    }

    fn advance_clocks(&mut self, dt: f32) {
        let mut live = HashSet::new();
        let mut clips: Vec<(u64, String)> = Vec::new();
        for h in self.herds.horses() {
            clips.push((h.id, self.clip_override.get(&h.id).map_or_else(|| h.clip.clone(), |c| c.to_string())));
        }
        for (id, clip) in clips {
            live.insert(id);
            let entry = self.clocks.entry(id).or_insert_with(|| (clip.clone(), 0.0));
            if entry.0 != clip {
                *entry = (clip, 0.0);
            }
            entry.1 += dt;
        }
        self.clocks.retain(|id, _| live.contains(id));
        if self.tamed.is_some() {
            if self.tamed_clock.0 != self.tamed_draw_clip {
                self.tamed_clock = (self.tamed_draw_clip.clone(), 0.0);
            }
            self.tamed_clock.1 += dt;
        }
    }

    /// Every horse to draw: wild herd horses (dead ones while their body is still there), the tamed
    /// horse and the pose showcase.
    pub fn draws(&self) -> Vec<DrawHorse> {
        let coats = HorseCoat::all();
        let mut out: Vec<DrawHorse> = self
            .herds
            .horses()
            .map(|h| DrawHorse {
                key: h.id,
                model: coats[h.coat_idx as usize % coats.len()].model_name(),
                position: h.position,
                yaw: h.yaw,
                clip: self.drawn_wild_clip(h.id, &h.clip),
                clock: self.clocks.get(&h.id).map_or(0.0, |c| c.1),
                phase: phase_of(h.wild_uid),
            })
            .collect();
        if let Some(t) = &self.tamed {
            // V10 V7: a barded horse shows the dark coat look (simple armor tint)
            let model = if self.care.barded { HorseCoat::Black.model_name() } else { t.coat.model_name() };
            out.push(DrawHorse {
                key: TAMED_KEY,
                model,
                position: t.position,
                yaw: t.yaw,
                clip: self.tamed_draw_clip.clone(),
                clock: self.tamed_clock.1,
                phase: phase_of(t.id),
            });
        }
        out.extend(self.showcase.iter().enumerate().map(|(i, s)| DrawHorse { key: SHOWCASE_KEY - i as u64, clock: self.time, ..s.clone() }));
        out
    }

    /// Sets the pose showcase (`--horse=coats`). Empty clears it.
    pub fn set_showcase(&mut self, draws: Vec<DrawHorse>) {
        self.showcase = draws;
    }

    /// Gun targets of the live wild horses (the tamed horse is never a target).
    pub fn wild_gun_targets(&self) -> Vec<GunTarget> {
        self.herds
            .horses()
            .filter(|h| !h.is_dead())
            .flat_map(|h| horse_gun_targets(h.id, h.position, h.yaw))
            .collect()
    }

    pub fn wild_melee_targets(&self) -> Vec<MeleeTarget> {
        self.herds
            .horses()
            .filter(|h| !h.is_dead())
            .map(|h| horse_melee_target(h.id, h.position))
            .collect()
    }

    /// Damage to a wild horse. `knockback` points away from the shooter. True when it died now.
    pub fn hit_wild(&mut self, id: u64, damage: f32, knockback: Vec3) -> bool {
        let Some(pos) = self.herds.horses().find(|h| h.id == id).map(|h| h.position) else {
            return false;
        };
        self.hits.push(id);
        self.herds.hit_wild(id, damage, pos - knockback.normalize_or_zero())
    }

    /// Live wild horses (dead bodies not counted).
    pub fn horse_count(&self) -> usize {
        self.herds.horses().filter(|h| !h.is_dead()).count()
    }

    /// Herds with at least one live horse.
    pub fn herd_count(&self) -> usize {
        self.herds
            .horses()
            .filter(|h| !h.is_dead())
            .map(|h| h.herd_uid)
            .collect::<HashSet<_>>()
            .len()
    }
}
