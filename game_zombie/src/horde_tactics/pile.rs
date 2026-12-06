//! Pure wall pile-up and climb-over state machine (R83 S15).
//!
//! When blocked zombies stack at a camp wall (`>= minCountToStack` within `clusterRadiusM`),
//! eligible climbers rise on top of the pile and climb over the wall, subject to strict caps
//! (`maxActiveClimbers`, `maxClimbersPerSpot`, `maxClimbOversPerSiege`). If supporting zombies
//! at the base are killed, unsupported climbers fall back down.

use std::collections::{HashMap, HashSet};

use glam::{Vec2, Vec3};

use super::config::PileTacticsConfig;
use super::tactics::{side_wall_spot, to_camp_local, CampSide};

/// Snapshot of one zombie passed into [`PileTracker::step`].
#[derive(Clone, Debug)]
pub struct PileMember {
    pub id: u64,
    pub kind: String,
    pub position: Vec3,
    pub ground_y: f32,
    pub banging: bool,
    pub staggered: bool,
    pub dead: bool,
}

/// Active climbing role for one zombie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PileRole {
    /// Climbing up the outside of the wall on a pile of zombies.
    Rising {
        wall_spot: Vec3,
        inside_spot: Vec3,
        side: CampSide,
        climb_y: f32,
        target_height: f32,
        falling: bool,
    },
    /// Moving horizontally across the top of the wall into camp.
    Crossing {
        inside_spot: Vec3,
        side: CampSide,
        climb_y: f32,
    },
    /// Dropping to ground height inside the camp after crossing the wall.
    Descending {
        climb_y: f32,
    },
    /// Has climbed over the wall this siege; now hunts inside camp.
    ClimbedOver,
}

/// Per-frame position and animation override for a zombie actively climbing or descending.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PilePoseOverride {
    pub position: Vec3,
    pub yaw: f32,
    pub crossing: bool,
}

/// Visual pile cluster marker for the F1 debug view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PileSpotInfo {
    pub pos: Vec3,
    pub base_count: usize,
    pub climber_count: usize,
}

/// Output of one [`PileTracker::step`] call.
#[derive(Clone, Debug, Default)]
pub struct PileStepOut {
    pub overrides: HashMap<u64, PilePoseOverride>,
    pub newly_climbed_over: Vec<u64>,
    pub spots: Vec<PileSpotInfo>,
}

/// Tracks active wall pile-ups and enforces climb-over caps across a siege.
#[derive(Clone, Debug, Default)]
pub struct PileTracker {
    roles: HashMap<u64, PileRole>,
    climbed_over_count: usize,
    spot_cooldowns: Vec<(Vec3, f32)>,
}

impl PileTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.roles.clear();
        self.climbed_over_count = 0;
        self.spot_cooldowns.clear();
    }

    /// Total zombies that have climbed over a camp wall in the current siege.
    pub fn climbed_over_count(&self) -> usize {
        self.climbed_over_count
    }

    /// Number of zombies currently mid-climb or crossing a wall.
    pub fn active_climber_count(&self) -> usize {
        self.roles
            .values()
            .filter(|r| !matches!(r, PileRole::ClimbedOver))
            .count()
    }

    /// Role of a specific zombie, if any.
    pub fn role_of(&self, id: u64) -> Option<PileRole> {
        self.roles.get(&id).copied()
    }

    /// Set of zombie IDs that have climbed over a wall this siege.
    pub fn is_climbed_over(&self, id: u64) -> bool {
        matches!(self.roles.get(&id), Some(PileRole::ClimbedOver))
    }

    /// Steps pile-up formation, climbing, support-loss collapse, and wall crossing.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        dt: f32,
        members: &[PileMember],
        walls_up: bool,
        wall_height: f32,
        camp_center: Vec3,
        camp_yaw: f32,
        wall_radius: f32,
        cfg: &PileTacticsConfig,
    ) -> PileStepOut {
        let mut out = PileStepOut::default();
        if !walls_up || wall_height <= 0.0 || dt <= 0.0 {
            self.roles.retain(|_, r| matches!(r, PileRole::ClimbedOver));
            return out;
        }

        for (_, t) in &mut self.spot_cooldowns {
            *t = (*t - dt).max(0.0);
        }
        self.spot_cooldowns.retain(|(_, t)| *t > 0.0);

        let by_id: HashMap<u64, &PileMember> = members.iter().map(|m| (m.id, m)).collect();
        self.roles.retain(|id, r| {
            by_id.get(id).is_some_and(|m| {
                !m.dead && (matches!(r, PileRole::ClimbedOver) || !m.staggered)
            })
        });

        let base_ids = collect_base_ids(
            members,
            &self.roles,
            camp_center,
            camp_yaw,
            wall_radius,
            cfg.wall_band_m,
        );

        self.step_existing_climbers(
            dt,
            &by_id,
            &base_ids,
            camp_center,
            camp_yaw,
            wall_radius,
            cfg,
            &mut out,
        );

        self.try_promote_climbers(
            members,
            &base_ids,
            wall_height,
            camp_center,
            camp_yaw,
            wall_radius,
            cfg,
            &mut out,
        );

        out
    }

    #[allow(clippy::too_many_arguments)]
    fn step_existing_climbers(
        &mut self,
        dt: f32,
        by_id: &HashMap<u64, &PileMember>,
        base_ids: &[&PileMember],
        camp_center: Vec3,
        camp_yaw: f32,
        wall_radius: f32,
        cfg: &PileTacticsConfig,
        out: &mut PileStepOut,
    ) {
        let mut updates: Vec<(u64, Option<PileRole>)> = Vec::new();
        let active_crossing = self
            .roles
            .values()
            .filter(|r| matches!(r, PileRole::Crossing { .. } | PileRole::Descending { .. }))
            .count();
        let mut crossing_budget = cfg
            .max_climb_overs_per_siege
            .saturating_sub(self.climbed_over_count + active_crossing);

        let mut ids: Vec<u64> = self.roles.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            let Some(&m) = by_id.get(&id) else { continue };
            let Some(role) = self.roles.get(&id).copied() else { continue };
            match role {
                PileRole::ClimbedOver => {}
                PileRole::Rising {
                    wall_spot,
                    inside_spot,
                    side,
                    mut climb_y,
                    target_height,
                    mut falling,
                } => {
                    let support = count_nearby_base(base_ids, wall_spot, cfg.cluster_radius_m);
                    if support + 1 < cfg.min_count_to_stack {
                        falling = true;
                    }
                    if falling {
                        climb_y = (climb_y - cfg.fall_rate_mps * dt).max(0.0);
                        if climb_y <= 0.0 {
                            updates.push((id, None));
                            continue;
                        }
                        let pos = Vec3::new(m.position.x, m.ground_y + climb_y, m.position.z);
                        let yaw = face_toward(pos, inside_spot);
                        out.overrides.insert(id, PilePoseOverride { position: pos, yaw, crossing: false });
                        updates.push((id, Some(PileRole::Rising { wall_spot, inside_spot, side, climb_y, target_height, falling })));
                    } else {
                        climb_y = (climb_y + cfg.climb_rate_mps * dt).min(target_height);
                        if climb_y >= target_height && crossing_budget > 0 {
                            crossing_budget -= 1;
                            self.spot_cooldowns.push((wall_spot, cfg.spot_cooldown_sec));
                            let pos = Vec3::new(wall_spot.x, m.ground_y + climb_y, wall_spot.z);
                            let yaw = face_toward(pos, inside_spot);
                            out.overrides.insert(id, PilePoseOverride { position: pos, yaw, crossing: true });
                            updates.push((id, Some(PileRole::Crossing { inside_spot, side, climb_y })));
                        } else {
                            let step_xz = move_flat_toward(m.position, wall_spot, cfg.cross_speed_mps * 0.5, dt);
                            let pos = Vec3::new(step_xz.x, m.ground_y + climb_y, step_xz.z);
                            let yaw = face_toward(pos, inside_spot);
                            out.overrides.insert(id, PilePoseOverride { position: pos, yaw, crossing: false });
                            updates.push((id, Some(PileRole::Rising { wall_spot, inside_spot, side, climb_y, target_height, falling: false })));
                        }
                    }
                }
                PileRole::Crossing { inside_spot, side, climb_y } => {
                    let next_xz = move_flat_toward(m.position, inside_spot, cfg.cross_speed_mps, dt);
                    let pos = Vec3::new(next_xz.x, m.ground_y + climb_y, next_xz.z);
                    let yaw = face_toward(pos, inside_spot);
                    let local = to_camp_local(camp_center, camp_yaw, pos);
                    let inside_target = wall_radius - cfg.inside_inset_m * 0.6;
                    let past_wall = local.x.abs() <= inside_target && local.y.abs() <= inside_target;
                    let dist_left = Vec2::new(next_xz.x - inside_spot.x, next_xz.z - inside_spot.z).length();
                    if past_wall || dist_left <= 0.35 {
                        out.overrides.insert(id, PilePoseOverride { position: pos, yaw, crossing: true });
                        updates.push((id, Some(PileRole::Descending { climb_y })));
                    } else {
                        out.overrides.insert(id, PilePoseOverride { position: pos, yaw, crossing: true });
                        updates.push((id, Some(PileRole::Crossing { inside_spot, side, climb_y })));
                    }
                }
                PileRole::Descending { mut climb_y } => {
                    climb_y = (climb_y - cfg.fall_rate_mps * dt).max(0.0);
                    let pos = Vec3::new(m.position.x, m.ground_y + climb_y, m.position.z);
                    let yaw = face_toward(pos, camp_center);
                    if climb_y <= 0.01 {
                        self.climbed_over_count += 1;
                        out.newly_climbed_over.push(id);
                        updates.push((id, Some(PileRole::ClimbedOver)));
                    } else {
                        out.overrides.insert(id, PilePoseOverride { position: pos, yaw, crossing: false });
                        updates.push((id, Some(PileRole::Descending { climb_y })));
                    }
                }
            }
        }
        for (id, role) in updates {
            match role {
                Some(r) => { self.roles.insert(id, r); }
                None => { self.roles.remove(&id); }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn try_promote_climbers(
        &mut self,
        members: &[PileMember],
        base_ids: &[&PileMember],
        wall_height: f32,
        camp_center: Vec3,
        camp_yaw: f32,
        wall_radius: f32,
        cfg: &PileTacticsConfig,
        out: &mut PileStepOut,
    ) {
        let mut active_total = self.active_climber_count();
        let active_crossing = self
            .roles
            .values()
            .filter(|r| matches!(r, PileRole::Crossing { .. } | PileRole::Descending { .. }))
            .count();
        if self.climbed_over_count + active_total >= cfg.max_climb_overs_per_siege {
            // Even when climb-over cap is reached, still report spots for F1 view
            let _ = active_crossing;
        }

        let mut visited: HashSet<u64> = HashSet::new();
        for seed_m in base_ids {
            if visited.contains(&seed_m.id) {
                continue;
            }
            let cluster: Vec<&PileMember> = base_ids
                .iter()
                .copied()
                .filter(|other| flat_dist(seed_m.position, other.position) <= cfg.cluster_radius_m)
                .collect();
            for c in &cluster {
                visited.insert(c.id);
            }
            if cluster.len() < cfg.min_count_to_stack {
                continue;
            }

            let center = cluster.iter().fold(Vec3::ZERO, |acc, m| acc + m.position) / cluster.len() as f32;
            let local = to_camp_local(camp_center, camp_yaw, center);
            let side = CampSide::from_local(local);
            let lateral = match side {
                CampSide::North | CampSide::South => local.x,
                CampSide::East | CampSide::West => local.y,
            };
            // new: DECISIONS 2026-12-06 (0.6 m outside wall face for climber stack)
            let wall_spot = side_wall_spot(camp_center, camp_yaw, wall_radius, side, lateral, 0.6);
            let inside_spot = side_wall_spot(camp_center, camp_yaw, wall_radius, side, lateral, -cfg.inside_inset_m);

            let climbers_here = self
                .roles
                .values()
                .filter(|r| match r {
                    PileRole::Rising { wall_spot: s, .. } => flat_dist(*s, wall_spot) <= cfg.cluster_radius_m,
                    _ => false,
                })
                .count();
            out.spots.push(PileSpotInfo {
                pos: wall_spot,
                base_count: cluster.len(),
                climber_count: climbers_here,
            });

            if active_total >= cfg.max_active_climbers
                || climbers_here >= cfg.max_climbers_per_spot
                || self.climbed_over_count + active_total >= cfg.max_climb_overs_per_siege
                || self.spot_cooldowns.iter().any(|(s, _)| flat_dist(*s, wall_spot) <= cfg.cluster_radius_m)
            {
                continue;
            }

            if let Some(pick) = cluster
                .iter()
                .filter(|m| is_pile_eligible(m) && !self.roles.contains_key(&m.id))
                .min_by_key(|m| m.id)
            {
                let start_y = cfg.layer_step_m.min(wall_height * 0.5);
                let _ = members;
                self.roles.insert(
                    pick.id,
                    PileRole::Rising {
                        wall_spot,
                        inside_spot,
                        side,
                        climb_y: start_y,
                        target_height: wall_height + 0.15, // new: DECISIONS 2026-12-06 (0.15 m clearance over wall top)
                        falling: false,
                    },
                );
                let pos = Vec3::new(pick.position.x, pick.ground_y + start_y, pick.position.z);
                out.overrides.insert(
                    pick.id,
                    PilePoseOverride {
                        position: pos,
                        yaw: face_toward(pos, inside_spot),
                        crossing: false,
                    },
                );
                active_total += 1;
            }
        }
    }
}

fn is_pile_eligible(m: &PileMember) -> bool {
    !m.dead && !m.staggered && m.kind != "brute" && m.kind != "crawler"
}

fn collect_base_ids<'a>(
    members: &'a [PileMember],
    roles: &HashMap<u64, PileRole>,
    camp_center: Vec3,
    camp_yaw: f32,
    wall_radius: f32,
    wall_band_m: f32,
) -> Vec<&'a PileMember> {
    members
        .iter()
        .filter(|m| {
            if m.dead || roles.contains_key(&m.id) {
                return false;
            }
            let local = to_camp_local(camp_center, camp_yaw, m.position);
            let outside = local.x.abs() >= wall_radius - 0.5 || local.y.abs() >= wall_radius - 0.5;
            let ring_dist = ring_dist_local(local, wall_radius);
            outside && ring_dist <= wall_band_m
        })
        .collect()
}

fn ring_dist_local(local: Vec2, radius: f32) -> f32 {
    let ax = local.x.abs();
    let az = local.y.abs();
    if ax < radius && az < radius {
        radius - ax.max(az)
    } else {
        Vec2::new((ax - radius).max(0.0), (az - radius).max(0.0)).length()
    }
}

fn count_nearby_base(base: &[&PileMember], spot: Vec3, radius: f32) -> usize {
    base.iter().filter(|m| flat_dist(m.position, spot) <= radius).count()
}

fn flat_dist(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}

fn move_flat_toward(from: Vec3, goal: Vec3, speed: f32, dt: f32) -> Vec3 {
    let d = Vec2::new(goal.x - from.x, goal.z - from.z);
    let len = d.length();
    let step = speed * dt;
    if len <= step || len < 1e-4 {
        Vec3::new(goal.x, from.y, goal.z)
    } else {
        let dir = d / len;
        Vec3::new(from.x + dir.x * step, from.y, from.z + dir.y * step)
    }
}

fn face_toward(from: Vec3, to: Vec3) -> f32 {
    let dx = to.x - from.x;
    let dz = to.z - from.z;
    if dx * dx + dz * dz < 1e-6 {
        0.0
    } else {
        (-dx).atan2(-dz)
    }
}
