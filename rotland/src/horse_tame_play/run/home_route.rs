use super::*;

/// Where the home run starts and where it walks: 40 m outside the clear zone, on the line through
/// the camp's real gate, with the gate and the centre as the waypoints.
pub struct HomeRoute {
    pub start: Vec3,
    pub yaw: f32,
    pub waypoints: Vec<Vec2>,
    pub camp: Vec2,
    pub clear_m: f32,
}

/// Computes the home route from the first settlement (the real gate of the camp's walls).
pub fn home_route(wgen: &world::WorldGenerator, ground: &dyn Fn(f32, f32) -> f32) -> Option<HomeRoute> {
    let site = wgen.settlements().first()?;
    let wall_radius = CampLayoutConfigData::load_default().wall_radius;
    let clear_m = wgen.config().clear_radius;
    let center = Vec2::new(site.center.x, site.center.z);
    let gate = site.center + site.local(0.0, 0.0, -wall_radius);
    let dir = Vec2::new(gate.x - site.center.x, gate.z - site.center.z).normalize_or(Vec2::NEG_Y);
    // Scaled so the start is HOME_START_OUTSIDE_M beyond the clear zone's square, along the gate's line
    let reach = (clear_m + HOME_START_OUTSIDE_M) / dir.x.abs().max(dir.y.abs()).max(1e-4);
    let start2 = center + dir * reach;
    let start = Vec3::new(start2.x, ground(start2.x, start2.y), start2.y);
    Some(HomeRoute {
        start,
        yaw: yaw_facing(-dir),
        waypoints: vec![Vec2::new(gate.x, gate.z), center],
        camp: center,
        clear_m,
    })
}

/// Starts the home run: a tamed horse three metres to the player's side, and the run.
pub fn start_home(sim: &mut HorseSim, route: &HomeRoute, ground: &dyn Fn(f32, f32) -> f32) {
    let forward = Vec2::new(-route.yaw.sin(), -route.yaw.cos());
    let right = Vec2::new(-forward.y, forward.x);
    let at = Vec2::new(route.start.x, route.start.z) + right * SIDE_M;
    sim.tamed = Some(TamedHorse {
        id: TEST_TAMED_ID,
        wild_uid: None,
        coat: HorseCoat::Bay,
        name: "Bay horse".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::new(at.x, ground(at.x, at.y), at.y),
        yaw: route.yaw,
        clip: "idle".to_string(),
        speed: 0.0,
    });
    sim.tamed_draw_clip = "idle".to_string();
    sim.tame.run = Some(TameRun::home(route.waypoints.clone(), route.camp, route.clear_m, sim.tame_teleports));
}
