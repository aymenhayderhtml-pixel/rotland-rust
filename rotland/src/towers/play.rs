//! The radio towers in the game: placed from the world seed on hills, drawn as one prop each,
//! with a collider for the legs and the top platform, a hold-E climb and the `towers` save.

use game::towers::{TowerConfigData, Towers, place_towers};
use glam::{Vec2, Vec3};
use physics::PhysicsWorld;
use world::WorldGenerator;

use crate::props::{Placed, PropLibrary};

use super::colliders::tower_shapes;

/// One tower's place in the drawn world.
struct TowerSite {
    position: Vec3,
    yaw: f32,
}

/// What the player can climb right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TowerTarget {
    /// Index in the tower list.
    pub index: usize,
    /// The player stands on the top platform (E climbs down).
    pub at_top: bool,
    /// Sort distance (the nearest target wins).
    pub distance: f32,
}

/// One E press, followed frame by frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct ClimbHold {
    held_s: f32,
    done: bool,
}

impl ClimbHold {
    /// Moves the timer on by one frame. True once, when E has been held for `seconds`.
    fn step(&mut self, dt: f32, seconds: f32) -> bool {
        if self.done {
            return false;
        }
        self.held_s += dt.max(0.0);
        if self.held_s >= seconds.max(0.01) {
            self.done = true;
            return true;
        }
        false
    }

    fn progress(&self, seconds: f32) -> f32 {
        (self.held_s / seconds.max(0.01)).clamp(0.0, 1.0)
    }

    fn reset(&mut self) {
        *self = Self::default();
    }
}

/// The tower runtime: the pure tower state plus the world positions and the climb hold.
#[derive(Default)]
pub struct TowerPlay {
    towers: Towers,
    cfg: Option<TowerConfigData>,
    sites: Vec<TowerSite>,
    built: bool,
    colliders_added: bool,
    hold: ClimbHold,
    hold_index: Option<usize>,
    /// A save value read before the towers were built (applied after the build).
    pending_save: Option<serde_json::Value>,
}

impl TowerPlay {
    /// Builds the towers from the world seed once. Does nothing after that.
    pub fn ensure_built(&mut self, world_gen: &WorldGenerator) {
        if self.built {
            return;
        }
        self.built = true;
        let cfg = match self.cfg.clone() {
            Some(cfg) => cfg,
            None => match TowerConfigData::from_repo() {
                Ok(cfg) => cfg,
                Err(e) => {
                    log::warn!("towers: {e}; no radio towers");
                    return;
                }
            },
        };
        // Keep the towers out of the camp (its flat lot is not a hill anyway).
        let camp = world_gen
            .settlements()
            .first()
            .map(|s| Vec2::new(s.center.x, s.center.z));
        let camp_clear = world_gen.config().clear_radius + 30.0;
        let spots = place_towers(
            world_gen.seed(),
            &cfg,
            |x, z| world_gen.height(x, z),
            |p| {
                world_gen.indoors(p.x, p.y)
                    || !world_gen.loot_spot_is_dry(p)
                    || camp.is_some_and(|c| p.distance(c) < camp_clear)
            },
        );
        self.towers = Towers::new(&spots);
        self.sites = spots
            .iter()
            .map(|s| TowerSite {
                position: Vec3::new(
                    s.position.x,
                    world_gen.height(s.position.x, s.position.y),
                    s.position.y,
                ),
                yaw: yaw_for(&s.id),
            })
            .collect();
        self.cfg = Some(cfg);
        if let Some(value) = self.pending_save.take() {
            self.towers.load_save(&value);
        }
    }

    /// Adds one compound collider per tower (four legs and the top platform) once.
    pub fn ensure_colliders(&mut self, physics: &mut PhysicsWorld) {
        if self.colliders_added {
            return;
        }
        let Some(cfg) = self.cfg.clone() else {
            return;
        };
        if self.sites.is_empty() {
            self.colliders_added = true;
            return;
        }
        self.colliders_added = true;
        let shapes = tower_shapes(&cfg);
        for site in &self.sites {
            physics.add_static(&shapes, site.position, site.yaw, 1.0);
        }
    }

    /// The save value stored under `towers`.
    pub fn to_save(&self) -> serde_json::Value {
        self.towers.to_save()
    }

    /// Restores the saved climbed flags.
    pub fn load_from_save(&mut self, value: &serde_json::Value) {
        if self.cfg.is_some() {
            self.towers.load_save(value);
        } else {
            self.pending_save = Some(value.clone());
        }
    }

    /// The drawn towers this frame.
    pub fn placed(
        &self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
    ) -> Vec<Placed> {
        let Some(cfg) = &self.cfg else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for site in &self.sites {
            let Some(slot) = library.get(device, pack, &cfg.model, false) else {
                continue;
            };
            out.push(library.place(slot, site.position, site.yaw, 1.0));
        }
        out
    }

    /// The nearest tower in reach, if any.
    pub fn target(&self, player: Vec3) -> Option<TowerTarget> {
        let cfg = self.cfg.as_ref()?;
        let mut best: Option<TowerTarget> = None;
        for (index, site) in self.sites.iter().enumerate() {
            let flat = Vec2::new(player.x - site.position.x, player.z - site.position.z).length();
            if flat > cfg.interact_range_m {
                continue;
            }
            let rise = player.y - site.position.y;
            // new: DECISIONS 2026-12-10 (height weighs a quarter of the flat distance so the nearest tower wins)
            let distance = flat + rise.abs() * 0.25;
            // new: DECISIONS 2026-12-10 (above half the tower height the player is on the top platform)
            let at_top = rise > cfg.top_height_m * 0.5;
            if best.is_none_or(|b| distance < b.distance) {
                best = Some(TowerTarget {
                    index,
                    at_top,
                    distance,
                });
            }
        }
        best
    }

    /// Where the climb of `index` puts the player: the top platform, or the base from the top.
    /// The 0.1 m lift lets the player settle onto the platform or the ground.
    pub fn destination(&self, index: usize, at_top: bool) -> Option<Vec3> {
        let site = self.sites.get(index)?;
        let cfg = self.cfg.as_ref()?;
        Some(if at_top {
            site.position + Vec3::Y * 0.1
        } else {
            site.position + Vec3::Y * (cfg.top_height_m + 0.1)
        })
    }

    /// Steps the E hold for tower `index`; true when it completes.
    pub fn step_hold(&mut self, index: usize, held: bool, dt: f32) -> bool {
        if self.hold_index != Some(index) {
            self.hold.reset();
            self.hold_index = Some(index);
        }
        if !held {
            self.hold.reset();
            return false;
        }
        let seconds = self.climb_seconds();
        self.hold.step(dt, seconds)
    }

    /// Marks tower `index` climbed (the map reveal happens in the frame step).
    pub fn mark_climbed(&mut self, index: usize) {
        self.towers.climb(index);
        self.hold.reset();
    }

    /// Positions of the towers climbed since the last call.
    pub fn take_pending(&mut self) -> Vec<Vec2> {
        self.towers.take_pending()
    }

    /// Forgets a half-done hold.
    pub fn reset_hold(&mut self) {
        self.hold.reset();
        self.hold_index = None;
    }

    /// How far the current hold has gone (0..1).
    pub fn hold_progress(&self) -> f32 {
        self.hold.progress(self.climb_seconds())
    }

    fn climb_seconds(&self) -> f32 {
        self.cfg.as_ref().map_or(1.0, |c| c.climb_seconds)
    }

    /// The map fog radius shown after a climb.
    pub fn reveal_radius(&self) -> f32 {
        self.cfg.as_ref().map_or(0.0, |c| c.reveal_radius_m)
    }

    /// The map pin label shown after a climb.
    pub fn marker_label(&self) -> &str {
        self.cfg
            .as_ref()
            .map_or("Radio Tower", |c| c.marker_label.as_str())
    }

    /// The map pin colour key shown after a climb.
    pub fn marker_color(&self) -> &str {
        self.cfg
            .as_ref()
            .map_or("yellow", |c| c.marker_color.as_str())
    }
}

/// A stable turn for a tower's model from its id.
fn yaw_for(id: &str) -> f32 {
    let h = id
        .bytes()
        .fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    (h % 360) as f32 * std::f32::consts::PI / 180.0
}
