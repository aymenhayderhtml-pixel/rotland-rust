//! The stadium horde's real zombies (R45-05). The counts and the timing are pure, in
//! `game_zombie::stadium_horde`; this file only spawns, moves on and removes the real ones.

use game::stadium_horde::{
    HordeSplit, StadiumHordeConfig, gate_for_member, may_despawn, roam_point, split_counts,
    wants_real,
};
use game::zombie::ZombieState;
use glam::{Vec2, Vec3};
use physics::PhysicsWorld;
use world::WorldGenerator;
use world::metro::stadium::{GATE_COUNT, StadiumSite, stadium_site};

use crate::zombies::Zombies;

/// A route id no avenue uses: keeps these zombies out of the director and the avenue herd code.
pub const STADIUM_ROUTE_ID: u32 = u32::MAX; // new: DECISIONS 2026-11-28

/// Outside members stand this far (metres, at least) from their gate.
const SPREAD_MIN_M: f32 = 6.0; // new: DECISIONS 2026-11-28
/// ...and at most this much further out (6 to 10 m in all).
const SPREAD_RANGE_M: f32 = 4.0; // new: DECISIONS 2026-11-28
/// Golden angle in radians: spreads members round their gate without clumping.
const GOLDEN_ANGLE: f32 = 2.399_963; // new: DECISIONS 2026-11-28
/// Scatter per metre of a zombie's position, so roam picks change as it walks.
const ROAM_SCATTER: f32 = 0.031; // new: DECISIONS 2026-11-28
/// Golden-ratio fraction: a stable scatter for member spots.
const FRAC_A: f32 = 0.618_034; // new: DECISIONS 2026-11-28
/// Second scatter fraction (1 - FRAC_A), so the pitch spots do not line up.
const FRAC_B: f32 = 0.381_966; // new: DECISIONS 2026-11-28

/// One real zombie of the horde: member index, zombie id, and whether it was spawned on the
/// pitch (`true`) or outside (`false`).
type RealMember = (usize, u64, bool);

/// Real zombies of the stadium horde. Default is "no horde yet".
#[derive(Default)]
pub struct StadiumHordeRuntime {
    cfg: Option<StadiumHordeConfig>,
    cfg_loaded: bool,
    site: Option<StadiumSite>,
    members: Vec<RealMember>,
    /// Members that died today: not made real again until the hour wraps past midnight.
    killed: Vec<usize>,
    last_hour: f32,
}

fn frac(x: f32) -> f32 {
    x - x.floor()
}

/// World XZ spot of a member: a pitch point when inside, else a spread point round its gate.
fn member_spot(site: &StadiumSite, member: usize, inside: bool) -> Vec2 {
    let m = member as f32;
    if inside {
        let u = frac(m * FRAC_A) * 2.0 - 1.0;
        let v = frac(m * FRAC_B) * 2.0 - 1.0;
        return site.to_world(u * site.pitch_half.x, v * site.pitch_half.y);
    }
    let gate = site.gates[gate_for_member(member, GATE_COUNT)];
    let angle = m * GOLDEN_ANGLE;
    let r = SPREAD_MIN_M + SPREAD_RANGE_M * frac(m * FRAC_A);
    gate + Vec2::new(angle.cos(), angle.sin()) * r
}

/// World spot at the stadium's middle (where the Stadium Brute boss stands), when this world
/// has a stadium.
pub fn boss_spot(world_gen: &WorldGenerator, physics: &PhysicsWorld) -> Option<Vec3> {
    let site = stadium_site(world_gen.metro_layout()?)?;
    let (x, z) = (site.centre.x, site.centre.y);
    let y = physics.ground_height(x, z).unwrap_or_else(|| world_gen.height(x, z));
    Some(Vec3::new(x, y, z))
}

impl StadiumHordeRuntime {
    /// Number of real horde zombies tracked right now (for the stats).
    pub fn real_count(&self) -> usize {
        self.members.len()
    }

    /// Inside and outside counts at `hour`, once the config is loaded (None before the first tick).
    pub fn split(&self, hour: f32) -> Option<HordeSplit> {
        self.cfg.as_ref().map(|cfg| split_counts(hour, cfg))
    }

    /// Loads the config once and finds the stadium site from the city layout.
    fn ensure_init(&mut self, world_gen: &WorldGenerator) {
        if !self.cfg_loaded {
            self.cfg = StadiumHordeConfig::from_repo().ok();
            self.cfg_loaded = true;
        }
        if self.site.is_none() {
            self.site = world_gen.metro_layout().and_then(stadium_site);
        }
    }

    /// One frame: drop the real members that are far or lost, then make real the members in
    /// range while the hard cap has room. Dead members stay dead for the day.
    pub fn tick(
        &mut self,
        hour: f32,
        player: Vec3,
        hard_cap: usize,
        zombies: &mut Zombies,
        physics: &PhysicsWorld,
        world_gen: &WorldGenerator,
    ) {
        self.ensure_init(world_gen);
        let (Some(cfg), Some(site)) = (self.cfg.as_ref(), self.site.as_ref()) else {
            return;
        };
        if hour < self.last_hour {
            self.killed.clear(); // the hour wrapped past midnight: a new day
        }
        self.last_hour = hour;
        let split = split_counts(hour, cfg);
        let player_xz = Vec2::new(player.x, player.z);

        // 1. Keep, or remove, the real members.
        let mut keep: Vec<RealMember> = Vec::with_capacity(self.members.len());
        let mut remove: Vec<u64> = Vec::new();
        for &(member, id, inside) in &self.members {
            let Some(z) = zombies.list.iter().find(|z| z.id == id) else {
                continue; // already gone
            };
            if z.health.is_dead() {
                self.killed.push(member);
                continue;
            }
            let dist = Vec2::new(z.position.x, z.position.z).distance(player_xz);
            let chasing = matches!(z.brain.state(), ZombieState::Chase | ZombieState::Attack);
            let wrong_group = (member < split.inside) != inside;
            if may_despawn(dist, chasing, cfg) || (wrong_group && !chasing) {
                remove.push(id);
            } else {
                keep.push((member, id, inside));
            }
        }
        if !remove.is_empty() {
            zombies.despawn(&remove);
        }
        self.members = keep;

        // 1b. Outside members that are idle walk out along the streets to a new roam point.
        if let Some(site) = self.site.as_ref() {
            for &(member, id, inside) in &self.members {
                if inside {
                    continue;
                }
                let Some(z) = zombies.list.iter_mut().find(|z| z.id == id) else {
                    continue;
                };
                let arrived = z.brain.goal().distance(z.position) <= cfg.roam_arrive_m;
                let idle = z.brain.state() == ZombieState::Idle;
                if !(idle || (z.brain.state() == ZombieState::Wander && arrived)) {
                    continue;
                }
                let gate = site.gates[gate_for_member(member, GATE_COUNT)];
                let unit = frac(member as f32 * FRAC_A + (z.position.x + z.position.z) * ROAM_SCATTER);
                let spot = roam_point(gate, site.centre, unit, cfg);
                let ground = physics
                    .ground_height(spot.x, spot.y)
                    .unwrap_or_else(|| world_gen.height(spot.x, spot.y));
                z.brain.walk_to_spot(Vec3::new(spot.x, ground, spot.y));
            }
        }

        // 2. Make real the members in range, while the cap has room.
        for member in 0..cfg.total {
            if self.members.iter().any(|&(m, _, _)| m == member) || self.killed.contains(&member) {
                continue;
            }
            let inside = member < split.inside;
            let spot = member_spot(site, member, inside);
            if !wants_real(spot.distance(player_xz), cfg) {
                continue;
            }
            if hard_cap.saturating_sub(zombies.alive()) == 0 {
                break;
            }
            let ground = physics
                .ground_height(spot.x, spot.y)
                .unwrap_or_else(|| world_gen.height(spot.x, spot.y));
            let at = Vec3::new(spot.x, ground, spot.y);
            if let Some(id) = zombies.spawn_kind("walker", at) {
                if let Some(z) = zombies.list.iter_mut().find(|z| z.id == id) {
                    z.herd_route = Some(STADIUM_ROUTE_ID);
                }
                self.members.push((member, id, inside));
            }
        }
    }
}
