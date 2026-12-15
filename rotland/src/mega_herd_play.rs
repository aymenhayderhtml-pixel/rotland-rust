//! R80 runtime wiring for wandering mega-herds: connects `game::wandering_herds` to
//! `WorldGenerator`, `Zombies`, `HordeSet`, R79 noise heat/events, HUD/map warnings, and saves.

use std::collections::HashMap;

use game::wandering_herds::{
    MegaHerdConfig, MegaHerdManager, MegaHerdSaveState, RouteGraph, dir_from_yaw,
};
use glam::{Vec2, Vec3};
use physics::PhysicsWorld;
use world::WorldGenerator;

use crate::hud::Hud;
use crate::play::PlayState;
use crate::zombies::Zombies;

mod tick;

/// Route-id base well clear of New Halden avenues (`0..100`) and stadium (`u32::MAX`).
pub const MEGA_HERD_ROUTE_BASE: u32 = 1_000_000;
const NOTICE_RANGE_M: f32 = 35.0; // new: DECISIONS 2026-12-06 (active herd aggro check range)
const DEBUG_ROUTE_RADIUS_M: f32 = 500.0; // new: DECISIONS 2026-12-06 (F1 debug route cull radius)
const DEBUG_ROUTE_STEP_M: f32 = 25.0; // new: DECISIONS 2026-12-06 (F1 debug route segment step)
const APPROACH_CAMERA_DIST_M: f32 = 42.0; // new: DECISIONS 2026-12-06 (mega_herd scene camera distance)

/// Subdivided F1 route lines `(start, end)` and herd markers `(pos, size, lured)`.
pub type DebugOverlay = (Vec<(Vec3, Vec3)>, Vec<(Vec3, u32, bool)>);

/// Runtime state for the world's wandering mega-herds.
#[derive(Default)]
pub struct MegaHerdRuntime {
    pub manager: Option<MegaHerdManager>,
    pending_save: Option<MegaHerdSaveState>,
    route_leaders: HashMap<u32, u64>,
    last_warn_at: HashMap<u32, f64>,
    active_banner: Option<String>,
}

impl MegaHerdRuntime {
    /// Initializes `MegaHerdManager` once from `world_gen`.
    pub fn ensure_init(&mut self, world_gen: &WorldGenerator, seed: u64) {
        if self.manager.is_some() {
            return;
        }
        let cfg = match MegaHerdConfig::load_default() {
            Ok(c) => c,
            Err(e) => {
                log::warn!("data/mega_herds.json not loaded: {e}");
                return;
            }
        };
        let camp_site = world_gen.settlements().first();
        let camp_center = camp_site.map(|s| Vec2::new(s.center.x, s.center.z));
        let player_start = camp_site
            .map(|s| {
                let p = s.respawn_point(world_gen.config());
                Vec2::new(p.x, p.z)
            })
            .unwrap_or(Vec2::ZERO);
        let safe_half = world_gen.config().safe_zone_half;
        let extra_slice: Vec<&[Vec2]> = world_gen
            .metro_world()
            .map(|m| m.highway.points.as_slice())
            .into_iter()
            .collect();
        let graph = RouteGraph::from_world(
            world_gen.roads(),
            world_gen.towns(),
            &extra_slice,
            &cfg,
            camp_center,
            safe_half,
        );
        let mut mgr = MegaHerdManager::new(cfg, graph, seed, player_start, camp_center, safe_half);
        if let Some(saved) = self.pending_save.take() {
            mgr.from_save_state(&saved);
        }
        self.manager = Some(mgr);
    }


    pub fn hud_banner(&self) -> Option<&str> {
        self.active_banner.as_deref()
    }

    pub fn nearby_map_markers(&self, player: Vec2) -> Vec<(Vec2, String)> {
        let Some(mgr) = self.manager.as_ref() else {
            return Vec::new();
        };
        mgr.nearby_warnings(player)
            .into_iter()
            .map(|w| (w.position, mgr.config().format_map_label(w.size)))
            .collect()
    }

    pub fn to_save(&self) -> Option<serde_json::Value> {
        let mgr = self.manager.as_ref()?;
        serde_json::to_value(mgr.to_save_state()).ok()
    }

    pub fn restore_save(&mut self, value: &serde_json::Value) {
        if let Ok(state) = serde_json::from_value::<MegaHerdSaveState>(value.clone()) {
            if let Some(mgr) = self.manager.as_mut() {
                mgr.from_save_state(&state);
            } else {
                self.pending_save = Some(state);
            }
        }
    }

    /// `(herd_count, total_members, real_members, near_count)` for `--stats`.
    pub fn stats_counts(&self, player: Vec2) -> (usize, u32, u32, usize) {
        let Some(mgr) = self.manager.as_ref() else {
            return (0, 0, 0, 0);
        };
        let herds = mgr.herds();
        let total: u32 = herds.iter().map(|h| h.total_size()).sum();
        let real: u32 = herds.iter().map(|h| h.spawned_real).sum();
        let near = mgr.nearby_warnings(player).len();
        (herds.len(), total, real, near)
    }

    /// Subdivided F1 route lines and herd markers within `DEBUG_ROUTE_RADIUS_M` of `camera_pos`.
    pub fn debug_overlay(
        &self,
        camera_pos: Vec3,
        world_gen: Option<&WorldGenerator>,
    ) -> DebugOverlay {
        let Some(mgr) = self.manager.as_ref() else {
            return (Vec::new(), Vec::new());
        };
        let cam_xz = Vec2::new(camera_pos.x, camera_pos.z);
        let height_at = |p: Vec2| world_gen.map_or(camera_pos.y, |g| g.height(p.x, p.y) + 0.8);
        let mut lines = Vec::new();
        let graph = mgr.graph();
        let nodes = graph.nodes();
        for &(ia, ib) in graph.edges() {
            let (a, b) = (nodes[ia], nodes[ib]);
            if a.distance(cam_xz) > DEBUG_ROUTE_RADIUS_M && b.distance(cam_xz) > DEBUG_ROUTE_RADIUS_M {
                continue;
            }
            let steps = ((a.distance(b) / DEBUG_ROUTE_STEP_M).ceil() as usize).max(1);
            for s in 0..steps {
                let p0 = a.lerp(b, s as f32 / steps as f32);
                let p1 = a.lerp(b, (s + 1) as f32 / steps as f32);
                lines.push((
                    Vec3::new(p0.x, height_at(p0), p0.y),
                    Vec3::new(p1.x, height_at(p1), p1.y),
                ));
            }
        }
        let markers = mgr
            .herds()
            .iter()
            .filter(|h| h.total_size() > 0)
            .map(|h| {
                let p = Vec3::new(h.position.x, height_at(h.position) + 1.0, h.position.y);
                (p, h.total_size(), h.is_lured())
            })
            .collect();
        (lines, markers)
    }

    /// Deterministic pose for `setup.mega_herd = "approaching"`: places the player `APPROACH_CAMERA_DIST_M`
    /// ahead of herd 0 on its road, facing back toward the approaching mega-herd.
    pub fn setup_approaching_pose(
        &mut self,
        world_gen: &WorldGenerator,
        seed: u64,
    ) -> Option<(Vec2, f32)> {
        self.ensure_init(world_gen, seed);
        let mgr = self.manager.as_mut()?;
        let lure_dur = mgr.config().noise_lure_duration_s;
        let h = mgr.herds_mut().first_mut()?;
        let fwd = dir_from_yaw(h.heading);
        let player_xz = h.position + fwd * APPROACH_CAMERA_DIST_M;
        let to_herd = (h.position - player_xz).normalize_or_zero();
        let player_yaw = (-to_herd.x).atan2(-to_herd.y);
        h.lure_target = Some(player_xz);
        h.lure_timer = lure_dur;
        Some((player_xz, player_yaw))
    }
}

/// Frame entry point called from `frame_sim::update_sim`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn step_frame(
    dt: f32,
    play_state: &mut PlayState,
    zombies: &mut Zombies,
    player: Vec3,
    player_in_safe_zone: bool,
    noises_scratch: &[(Vec3, f32)],
    scream_noises: &[game::zombie::Noise],
    physics: &PhysicsWorld,
    world_gen: &WorldGenerator,
    seed: u64,
    hud: &mut Hud,
    adapt: &mut crate::rot_adapt_play::RotAdaptPlay,
    region: &crate::region_play::RegionPlay,
) {
    let mut noises = Vec::with_capacity(noises_scratch.len() + scream_noises.len());
    noises.extend_from_slice(noises_scratch);
    for n in scream_noises {
        noises.push((n.position, n.radius));
    }
    let hard_cap = play_state.spawner_hard_cap();
    play_state.mega_herds.tick(
        dt,
        player,
        player_in_safe_zone,
        hard_cap,
        &noises,
        zombies,
        physics,
        world_gen,
        seed,
        hud,
        adapt,
        region,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wandering_herds_runtime_old_save_without_key_keeps_defaults() {
        let mut rt = MegaHerdRuntime::default();
        assert!(rt.to_save().is_none());
        let world_gen = game::load_world_generator(42, paths::repo_path("data")).expect("world");
        rt.restore_save(&serde_json::json!({}));
        rt.ensure_init(&world_gen, 42);
        let mgr = rt.manager.as_ref().expect("initialized");
        assert_eq!(mgr.herds().len(), mgr.config().herd_count);
    }
}
