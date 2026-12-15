//! Tamed-horse bookkeeping on the sim (R51-06b): promoting a wild horse, resetting for a save or a
//! new game, and the per-frame shot and hit lists the taming rules read.

use glam::Vec3;

use game::horse_herds::HorseHerds;
use game::horses::{HorseCoat, HorseMode, TamedHorse};

use super::FIRST_HORSE_ID;
use super::sim::HorseSim;
use crate::horse_ride::RidePhase;
use crate::horse_tame_play::TameSession;
use game::horses::ride::RideState;

/// Most gunshots kept per frame (a shotgun blast is one shot; this only guards a runaway list).
// new: DECISIONS 2026-12-01 (shot list cap, a guard against a runaway frame list)
const MAX_SHOTS_PER_FRAME: usize = 16;

impl HorseSim {
    /// Takes a live wild horse out of its herd and makes it the tamed horse. Its position, yaw and
    /// clip clock carry over, so the drawn horse does not jump. Returns false if it is not alive.
    pub fn promote_wild(&mut self, id: u64, name: String) -> bool {
        let Some(h) = self.herds.horses().find(|h| h.id == id && !h.is_dead()) else {
            return false;
        };
        let coats = HorseCoat::all();
        let coat = coats[h.coat_idx as usize % coats.len()];
        let clip = self.drawn_wild_clip(id, &h.clip);
        let (wild_uid, position, yaw) = (h.wild_uid, h.position, h.yaw);
        self.herds.take(id);
        self.tamed_wild_ids.insert(wild_uid);
        self.tamed = Some(TamedHorse {
            id: wild_uid,
            wild_uid: Some(wild_uid),
            coat,
            name,
            mode: HorseMode::Follow,
            position,
            yaw,
            clip: "idle".to_string(),
            speed: 0.0,
        });
        self.tamed_draw_clip = clip.clone();
        self.tamed_clock = self.clocks.remove(&id).unwrap_or((clip, 0.0));
        self.clip_override.remove(&id);
        // V10 V7: the new horse's breed sets its saddlebag carry
        crate::horse_ride::breed::apply_carry(self);
        true
    }

    /// Forgets every horse state a save or a new game replaces: the tamed horse, the tamed uids,
    /// the taming progress, holds, clip data and the killed horses (the herds start again).
    pub fn reset_horses(&mut self) {
        let step = self.herds.config.clone();
        self.herds = HorseHerds::new(step);
        self.herds.set_first_id(FIRST_HORSE_ID);
        self.tamed = None;
        self.care = Default::default();
        self.ride = RideState::default();
        self.ride_phase = RidePhase::Off;
        self.tamed_wild_ids.clear();
        self.tame = TameSession::default();
        self.last_scared.clear();
        self.shots.clear();
        self.hits.clear();
        self.clip_override.clear();
        self.tamed_draw_clip = "idle".to_string();
        self.tame_teleports = 0;
        self.clocks.clear();
        self.tamed_clock = (String::new(), 0.0);
        self.reset_spots();
    }

    /// Records a gunshot's noise (centre and radius) for this frame's taming rules.
    pub fn push_shot(&mut self, pos: Vec3, radius: f32) {
        if self.shots.len() < MAX_SHOTS_PER_FRAME {
            self.shots.push((pos, radius));
        }
    }

    /// Clears the one-frame shot and hit lists (called at the end of each horse frame).
    pub fn clear_frame_events(&mut self) {
        self.shots.clear();
        self.hits.clear();
    }

    /// The live wild horse with this id, if any (dead bodies excluded).
    pub fn live_wild(&self, id: u64) -> Option<&game::horse_herds::WildHorse> {
        self.herds.horses().find(|h| h.id == id && !h.is_dead())
    }

    /// True while some wild horse with this wild uid is still in a herd.
    pub fn wild_uid_alive(&self, wild_uid: u64) -> bool {
        self.herds.horses().any(|h| h.wild_uid == wild_uid && !h.is_dead())
    }

    /// Shows the clip the tamed horse's health asks for (R53-07): die, rear, hurt or gallop away.
    /// A healthy horse keeps the gait clip the follow step chose.
    pub fn apply_danger_clip(&mut self) {
        let d = &self.danger;
        if let Some(clip) = super::clips::danger_clip(d.is_dead(), d.is_fleeing(), d.flee_s, d.hurt_clip_cd) {
            self.tamed_draw_clip = clip.to_string();
        }
    }
}
