//! The wall pile-up and climb-over state machine.

use std::collections::{HashMap, HashSet};

use glam::{Vec2, Vec3};

use super::super::config::PileTacticsConfig;
use super::super::tactics::{side_wall_spot, to_camp_local, CampSide};
use super::helpers::{
    collect_base_ids, count_nearby_base, face_toward, flat_dist, is_pile_eligible,
    move_flat_toward,
};
use super::types::{PileMember, PilePoseOverride, PileRole, PileSpotInfo, PileStepOut};

/// Tracks active wall pile-ups and enforces climb-over caps across a siege.
#[derive(Clone, Debug, Default)]
pub struct PileTracker {
    roles: HashMap<u64, PileRole>,
    climbed_over_count: usize,
    spot_cooldowns: Vec<(Vec3, f32)>,
}

/// Shared inputs for one climber step, plus the remaining climb-over budget.
struct ClimbStep<'a> {
    dt: f32,
    base_ids: &'a [&'a PileMember],
    camp_center: Vec3,
    camp_yaw: f32,
    wall_radius: f32,
    cfg: &'a PileTacticsConfig,
    crossing_budget: usize,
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
        let mut ctx = ClimbStep {
            dt,
            base_ids,
            camp_center,
            camp_yaw,
            wall_radius,
            cfg,
            crossing_budget: cfg
                .max_climb_overs_per_siege
                .saturating_sub(self.climbed_over_count + active_crossing),
        };

        let mut ids: Vec<u64> = self.roles.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            let Some(&m) = by_id.get(&id) else { continue };
            let Some(role) = self.roles.get(&id).copied() else { continue };
            self.step_climber(id, m, role, &mut ctx, out, &mut updates);
        }
        for (id, role) in updates {
            match role {
                Some(r) => { self.roles.insert(id, r); }
                None => { self.roles.remove(&id); }
            }
        }
    }

    fn step_climber(
        &mut self,
        id: u64,
        m: &PileMember,
        role: PileRole,
        ctx: &mut ClimbStep<'_>,
        out: &mut PileStepOut,
        updates: &mut Vec<(u64, Option<PileRole>)>,
    ) {
        match role {
            PileRole::ClimbedOver => {}
            PileRole::Rising { .. } => self.step_rising(id, m, role, ctx, out, updates),
            PileRole::Crossing { .. } => self.step_crossing(id, m, role, ctx, out, updates),
            PileRole::Descending { .. } => self.step_descending(id, m, role, ctx, out, updates),
        }
    }

    fn step_rising(
        &mut self,
        id: u64,
        m: &PileMember,
        role: PileRole,
        ctx: &mut ClimbStep<'_>,
        out: &mut PileStepOut,
        updates: &mut Vec<(u64, Option<PileRole>)>,
    ) {
        let PileRole::Rising {
            wall_spot,
            inside_spot,
            mut climb_y,
            target_height,
            mut falling,
        } = role else { return };
        let support = count_nearby_base(ctx.base_ids, wall_spot, ctx.cfg.cluster_radius_m);
        if support + 1 < ctx.cfg.min_count_to_stack {
            falling = true;
        }
        if falling {
            climb_y = (climb_y - ctx.cfg.fall_rate_mps * ctx.dt).max(0.0);
            if climb_y <= 0.0 {
                updates.push((id, None));
                return;
            }
            let pos = Vec3::new(m.position.x, m.ground_y + climb_y, m.position.z);
            let yaw = face_toward(pos, inside_spot);
            out.overrides.insert(id, PilePoseOverride { position: pos, yaw, crossing: false });
            updates.push((id, Some(PileRole::Rising { wall_spot, inside_spot, climb_y, target_height, falling })));
        } else {
            climb_y = (climb_y + ctx.cfg.climb_rate_mps * ctx.dt).min(target_height);
            if climb_y >= target_height && ctx.crossing_budget > 0 {
                ctx.crossing_budget -= 1;
                self.spot_cooldowns.push((wall_spot, ctx.cfg.spot_cooldown_sec));
                let pos = Vec3::new(wall_spot.x, m.ground_y + climb_y, wall_spot.z);
                let yaw = face_toward(pos, inside_spot);
                out.overrides.insert(id, PilePoseOverride { position: pos, yaw, crossing: true });
                updates.push((id, Some(PileRole::Crossing { inside_spot, climb_y })));
            } else {
                let step_xz = move_flat_toward(m.position, wall_spot, ctx.cfg.cross_speed_mps * 0.5, ctx.dt);
                let pos = Vec3::new(step_xz.x, m.ground_y + climb_y, step_xz.z);
                let yaw = face_toward(pos, inside_spot);
                out.overrides.insert(id, PilePoseOverride { position: pos, yaw, crossing: false });
                updates.push((id, Some(PileRole::Rising { wall_spot, inside_spot, climb_y, target_height, falling: false })));
            }
        }
    }

    fn step_crossing(
        &self,
        id: u64,
        m: &PileMember,
        role: PileRole,
        ctx: &ClimbStep<'_>,
        out: &mut PileStepOut,
        updates: &mut Vec<(u64, Option<PileRole>)>,
    ) {
        let PileRole::Crossing { inside_spot, climb_y } = role else { return };
        let next_xz = move_flat_toward(m.position, inside_spot, ctx.cfg.cross_speed_mps, ctx.dt);
        let pos = Vec3::new(next_xz.x, m.ground_y + climb_y, next_xz.z);
        let yaw = face_toward(pos, inside_spot);
        let local = to_camp_local(ctx.camp_center, ctx.camp_yaw, pos);
        let inside_target = ctx.wall_radius - ctx.cfg.inside_inset_m * 0.6;
        let past_wall = local.x.abs() <= inside_target && local.y.abs() <= inside_target;
        let dist_left = Vec2::new(next_xz.x - inside_spot.x, next_xz.z - inside_spot.z).length();
        if past_wall || dist_left <= 0.35 {
            out.overrides.insert(id, PilePoseOverride { position: pos, yaw, crossing: true });
            updates.push((id, Some(PileRole::Descending { climb_y })));
        } else {
            out.overrides.insert(id, PilePoseOverride { position: pos, yaw, crossing: true });
            updates.push((id, Some(PileRole::Crossing { inside_spot, climb_y })));
        }
    }

    fn step_descending(
        &mut self,
        id: u64,
        m: &PileMember,
        role: PileRole,
        ctx: &ClimbStep<'_>,
        out: &mut PileStepOut,
        updates: &mut Vec<(u64, Option<PileRole>)>,
    ) {
        let PileRole::Descending { mut climb_y } = role else { return };
        climb_y = (climb_y - ctx.cfg.fall_rate_mps * ctx.dt).max(0.0);
        let pos = Vec3::new(m.position.x, m.ground_y + climb_y, m.position.z);
        let yaw = face_toward(pos, ctx.camp_center);
        if climb_y <= 0.01 {
            self.climbed_over_count += 1;
            out.newly_climbed_over.push(id);
            updates.push((id, Some(PileRole::ClimbedOver)));
        } else {
            out.overrides.insert(id, PilePoseOverride { position: pos, yaw, crossing: false });
            updates.push((id, Some(PileRole::Descending { climb_y })));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn try_promote_climbers(
        &mut self,
        base_ids: &[&PileMember],
        wall_height: f32,
        camp_center: Vec3,
        camp_yaw: f32,
        wall_radius: f32,
        cfg: &PileTacticsConfig,
        out: &mut PileStepOut,
    ) {
        let mut active_total = self.active_climber_count();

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
                self.roles.insert(
                    pick.id,
                    PileRole::Rising {
                        wall_spot,
                        inside_spot,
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
