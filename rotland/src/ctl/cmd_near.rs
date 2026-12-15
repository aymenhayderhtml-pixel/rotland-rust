//! `near [r]`: the nearest things within `r` metres of the player, one short line each.
//! Counts zombies, bikes, cars and horses (tamed and wild). Animals and NPCs are not listed yet.

use glam::Vec3;

use super::commands::Ctx;

/// Most lines one `near` reply gives.
const MAX_LINES: usize = 20;

/// Nearest things within `radius` m: `OK near <n> (r <radius> m)` then `kind id dist height`.
pub fn near(ctx: &Ctx, radius: f32) -> String {
    let p: Vec3 = ctx.actors.player;
    let ground = |x: f32, z: f32| ctx.world.height(x, z);
    let mut found: Vec<(f32, String)> = Vec::new();
    let mut add = |kind: &str, id: String, at: Vec3| {
        let dist = p.distance(at);
        if dist <= radius {
            let height = at.y - ground(at.x, at.z);
            found.push((dist, format!("{kind} {id} {dist:.1} m h {height:.1} m")));
        }
    };
    if let Some(zombies) = ctx.actors.zombies.as_ref() {
        for z in zombies.list.iter().filter(|z| !z.health.is_dead()) {
            add("zombie", format!("{}:{}", z.kind, z.id), z.position);
        }
    }
    if let Some(bikes) = ctx.actors.bikes.as_ref() {
        for b in bikes.live() {
            add("bike", b.id.clone(), b.position());
        }
    }
    if let Some(cars) = ctx.actors.cars.as_ref() {
        for c in cars.live_cars() {
            add("car", c.id.clone(), c.body.position);
        }
    }
    if let Some(view) = ctx.actors.horses.as_ref() {
        if let Some(t) = view.sim.tamed.as_ref() {
            add("horse", format!("tamed:{}", t.name), t.position);
        }
        for h in view.sim.herds.horses().filter(|h| !h.is_dead()) {
            add("horse", format!("wild:{}", h.id), h.position);
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    if found.is_empty() {
        return format!("OK near 0 (r {radius:.0} m)");
    }
    let lines: Vec<String> = found.into_iter().take(MAX_LINES).map(|(_, l)| l).collect();
    format!("OK near {} (r {radius:.0} m)\n{}", lines.len(), lines.join("\n"))
}
