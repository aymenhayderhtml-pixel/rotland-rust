//! New Halden runtime wiring: metro zombie spawn profiles and slow avenue herds (R41-09).

use std::collections::HashMap;

use game::{
    MetroSpawnConfig, MetroSpawnProfile, StreetHerds, StreetHerdsSaveState,
    metro_profile_near_park, metro_profile_near_place,
};
use glam::{Vec2, Vec3};
use physics::PhysicsWorld;
use world::WorldGenerator;
use world::metro::park::{park_contains, park_site};
use world::metro::stadium::stadium_site;
use world::metro::{
    army_line_blocked_points, army_line_site, car_wall_sites, herd_routes_avoiding, place_sites,
};

use crate::zombies::Zombies;

mod herd_tick;

/// A herd member farther than this from the player has not noticed them, whatever its state.
const HERD_NOTICE_M: f32 = 35.0; // new: DECISIONS 2026-11-27

/// Normal horde chase speed when a street herd aggros on the player.
const CHASE_HORDE_SPEED: f32 = 2.2; // data: director.json speed

/// Returns the metro spawn profile at `player` if inside New Halden, else `None`.
pub fn metro_profile_at(
    world_gen: &WorldGenerator,
    player: Vec3,
    night: bool,
    cfg: &MetroSpawnConfig,
) -> Option<MetroSpawnProfile> {
    let layout = world_gen.metro_layout()?;
    let p = Vec2::new(player.x, player.z);
    let district = layout.district_at(p)?;
    // R45: the wild park is calm; the park is not a place, so the calm wins over the place boost.
    let in_park = park_site(layout).is_some_and(|s| park_contains(&s, p));
    if in_park {
        return Some(metro_profile_near_park(cfg, district.into(), night, true));
    }
    let stadium = stadium_site(layout);
    let near_place = cfg.place_danger.as_ref().is_some_and(|d| {
        let r2 = d.radius * d.radius;
        place_sites(layout).iter().any(|s| s.pos.distance_squared(p) <= r2)
            || army_line_site(layout).is_some_and(|s| s.origin.distance_squared(p) <= r2)
            || stadium.as_ref().is_some_and(|s| s.centre.distance_squared(p) <= r2) // R45-05
    });
    Some(metro_profile_near_place(cfg, district.into(), night, near_place))
}

/// Spawn ground check inside New Halden: never on a tower (the physics ray from above hits the
/// tower roof, so zombies used to spawn on roofs and never reached the player), only near the
/// street level. Outside the city it is the normal physics check.
pub fn metro_spawn_ground(world_gen: &WorldGenerator, physics: &PhysicsWorld, point: Vec3) -> Option<Vec3> {
    // R46a/R46b: a point underground in a station or a tunnel keeps its own floor Y (the physics ray
    // would hit the street)
    let stations = world_gen.subway_stations();
    let tunnels = world::metro::tunnel::subway_tunnels(&stations);
    if crate::light_underground::underground_in_subway(&stations, &tunnels, point) {
        return Some(point);
    }
    let feet = game::spawner::try_ground_physics(physics, point)?;
    let Some(metro) = world_gen.metro_world() else { return Some(feet) };
    if metro.in_tower_footprint(Vec2::new(point.x, point.z)) {
        return None;
    }
    let ground = world_gen.height(point.x, point.z);
    (feet.y <= ground + MAX_SPAWN_ABOVE_GROUND_M).then_some(feet)
}

/// A spawn more than this above the terrain is on a roof, a car or a set piece: skipped.
const MAX_SPAWN_ABOVE_GROUND_M: f32 = 1.5; // new: DECISIONS 2026-11-27

/// Manages New Halden's avenue zombie herds, syncing them with `Zombies` and `HordeSet`.
#[derive(Default)]
pub struct MetroHerdRuntime {
    pub herds: Option<StreetHerds>,
    pub speed: f32,
    route_leader: HashMap<u32, u64>,
    pending_save: Option<StreetHerdsSaveState>,
}

impl MetroHerdRuntime {
    /// Initializes `StreetHerds` once from `world_gen.metro_world()`.
    pub fn ensure_init(&mut self, world_gen: &WorldGenerator, seed: u64) {
        if self.herds.is_some() {
            return;
        }
        let Some(metro) = world_gen.metro_world() else {
            return;
        };
        let mut blocked: Vec<Vec2> = vec![metro.damage.fallen.pos];
        for (cw_pos, _) in car_wall_sites(metro) {
            blocked.push(cw_pos);
        }
        blocked.extend(army_line_blocked_points(metro));
        if let Some(end) = metro.highway.points.last() {
            let end_local = metro.layout.site.to_local(*end);
            if let Some(ave) = metro
                .layout
                .streets
                .iter()
                .filter(|s| s.avenue)
                .min_by(|a, b| {
                    a.closest_point(end_local)
                        .distance_squared(end_local)
                        .total_cmp(&b.closest_point(end_local).distance_squared(end_local))
                })
            {
                let (entrance, far) =
                    if ave.a.distance_squared(end_local) <= ave.b.distance_squared(end_local) {
                        (ave.a, ave.b)
                    } else {
                        (ave.b, ave.a)
                    };
                let inward = (far - entrance).normalize_or_zero();
                let first_block_mid = metro.layout.site.to_world(entrance + inward * 32.0); // new: DECISIONS 2026-11-27
                blocked.push(first_block_mid);
            }
        }
        let cfg = &metro.config.herds;
        let routes = herd_routes_avoiding(&metro.layout, cfg, &blocked, seed);
        let mut herds = StreetHerds::new(routes, cfg.clone());
        if let Some(saved) = self.pending_save.take() {
            herds.from_save_state(&saved);
        }
        self.speed = cfg.speed;
        self.herds = Some(herds);
    }

    /// Updates street herds: spawns/despawns walkers, drives walking targets, and handles aggro.
    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        world_time: f64,
        day: i32,
        player: Vec3,
        hard_cap: usize,
        zombies: &mut Zombies,
        physics: &PhysicsWorld,
        world_gen: &WorldGenerator,
        seed: u64,
        adapt: &mut crate::rot_adapt_play::RotAdaptPlay,
        region: &crate::region_play::RegionPlay,
    ) {
        self.ensure_init(world_gen, seed);
        let Some(herds) = self.herds.as_mut() else {
            return;
        };

        let orders = herds.update_with_day(
            world_time,
            day,
            player,
            &|route| {
                zombies
                    .list
                    .iter()
                    .filter(|z| z.herd_route == Some(route) && !z.health.is_dead())
                    .count()
            },
            &|x, z| physics.ground_height(x, z).unwrap_or_else(|| world_gen.height(x, z)),
        );

        for route in orders.despawn_routes {
            herd_tick::despawn_route(route, zombies, &mut self.route_leader);
        }

        for (route, positions) in orders.spawn {
            herd_tick::spawn_route(
                route,
                positions,
                hard_cap,
                zombies,
                self.speed,
                &mut self.route_leader,
                herds,
                player,
                world_time,
                adapt,
                region,
            );
        }

        // Detect noticed members and update each active herd's target & speed.
        let active_routes: Vec<(u32, u64)> =
            self.route_leader.iter().map(|(&r, &l)| (r, l)).collect();
        for (route, leader) in active_routes {
            herd_tick::update_active_route(
                route,
                leader,
                herds,
                zombies,
                player,
                world_time,
                self.speed,
            );
        }
    }

    /// Exports killed-on-day state for saving in `systems.extra["street_herds"]`.
    pub fn to_save(&self) -> Option<serde_json::Value> {
        let herds = self.herds.as_ref()?;
        serde_json::to_value(herds.to_save_state()).ok()
    }

    /// Restores killed-on-day state from `systems.extra["street_herds"]`.
    pub fn restore_save(&mut self, value: &serde_json::Value) {
        if let Ok(state) = serde_json::from_value::<StreetHerdsSaveState>(value.clone()) {
            if let Some(herds) = self.herds.as_mut() {
                herds.from_save_state(&state);
            } else {
                self.pending_save = Some(state);
            }
        }
    }
}

/// Timed use state for the 6-second surgery kit (R41-09).
#[derive(Default, Clone, Copy, Debug)]
pub struct SurgeryUse {
    pub remaining: f32,
    pub active: bool,
}

impl SurgeryUse {
    /// Starts the timed surgery kit action if not already active.
    pub fn start(&mut self, seconds: f32) -> bool {
        if self.active || seconds <= 0.0 {
            return false;
        }
        self.remaining = seconds;
        self.active = true;
        true
    }

    /// Advances the timer; returns `true` on the frame it completes.
    pub fn tick(&mut self, dt: f32) -> bool {
        if !self.active {
            return false;
        }
        self.remaining = (self.remaining - dt).max(0.0);
        if self.remaining <= 0.0 {
            self.active = false;
            true
        } else {
            false
        }
    }
}
