//! `get player|camera|entity <id>`: reads game values for tests. Numbers come from the same
//! places `state`, `cam` and `near` read them.

use glam::Vec3;

use super::cmd_near::things;
use super::cmd_state;
use super::cmd_world::nearest_territory;
use super::commands::Ctx;

/// `get player`: position, yaw (degrees), health, stamina, food, water, weapon, riding, territory.
pub fn player(ctx: &Ctx) -> String {
    let p = ctx.actors.player;
    let yaw = ctx.actors.player_ctrl.as_ref().map_or(0.0, |c| c.yaw.to_degrees());
    let stamina = ctx.actors.player_ctrl.as_ref().map_or("-".to_string(), |c| format!("{:.1}", c.stamina.current));
    let hp = ctx
        .actors
        .combat
        .as_ref()
        .map_or("-".to_string(), |c| format!("{:.0}/{:.0}", c.health.current(), c.health.max()));
    let (food, water) = match ctx.play.play.as_ref() {
        Some(ps) => (format!("{:.1}", ps.hunger.current()), format!("{:.1}", ps.thirst.current())),
        None => ("-".to_string(), "-".to_string()),
    };
    let weapon = ctx
        .play
        .play
        .as_ref()
        .and_then(|ps| ps.hotbar.equipped_item_id())
        .unwrap_or("none");
    let territory = nearest_territory(p).unwrap_or_else(|| "-".to_string());
    format!(
        "OK player pos {:.1} {:.1} {:.1} yaw {yaw:.1} hp {hp} stamina {stamina} food {food} water {water} weapon {weapon} riding {} territory {territory}",
        p.x,
        p.y,
        p.z,
        riding_name(ctx)
    )
}

/// `get camera`: the `cam` line, then the eye position in world metres.
pub fn camera(ctx: &Ctx) -> String {
    let e: Vec3 = ctx.render.camera.position;
    format!("{} eye {:.1} {:.1} {:.1}", cmd_state::cam(ctx), e.x, e.y, e.z)
}

/// `get entity <id>`: one line like `near` prints the thing, with health and state where it has them.
pub fn entity(ctx: &Ctx, id: &str) -> String {
    let Some(thing) = things(ctx).into_iter().find(|t| t.id == id) else {
        return format!("ERR no entity {id}");
    };
    let p = thing.at;
    let mut line = format!("OK {} {} pos {:.1} {:.1} {:.1}", thing.kind, thing.id, p.x, p.y, p.z);
    let (terrain, physics) = ground_pair(ctx, p.x, p.z);
    line.push_str(&format!(" above ground {:.2}", p.y - physics.unwrap_or(terrain)));
    if let Some((hp, state)) = zombie_stats(ctx, id).or_else(|| horse_stats(ctx, id)) {
        if let Some(hp) = hp {
            line.push_str(&format!(" hp {hp}"));
        }
        line.push_str(&format!(" state {state}"));
    }
    line
}

/// `ground <x> <z>`: terrain height and physics ground height (the ray hit, `none` if no collider).
pub fn ground(ctx: &Ctx, x: f32, z: f32) -> String {
    let (terrain, physics) = ground_pair(ctx, x, z);
    let phys = physics.map_or("none".to_string(), |y| format!("{y:.2}"));
    format!("OK ground {x:.1} {z:.1} terrain {terrain:.2} physics {phys}")
}

/// Terrain height and the physics ground under (x, z), from the same sources the zombies and player use.
fn ground_pair(ctx: &Ctx, x: f32, z: f32) -> (f32, Option<f32>) {
    (ctx.world.height(x, z), ctx.world.physics.ground_height(x, z))
}

/// Health and state of a zombie id (`kind:id`), when it is loaded.
fn zombie_stats(ctx: &Ctx, id: &str) -> Option<(Option<String>, String)> {
    let z = ctx.actors.zombies.as_ref()?.list.iter().find(|z| format!("{}:{}", z.kind, z.id) == id)?;
    let hp = format!("{:.0}/{:.0}", z.health.current(), z.health.max());
    Some((Some(hp), format!("{:?}", z.brain.state()).to_lowercase()))
}

/// Health and state of a wild horse, or the mode of the tamed horse; None for other ids.
fn horse_stats(ctx: &Ctx, id: &str) -> Option<(Option<String>, String)> {
    let view = ctx.actors.horses.as_ref()?;
    if let Some(name) = id.strip_prefix("tamed:") {
        let t = view.sim.tamed.as_ref().filter(|t| t.name == name)?;
        return Some((None, format!("{:?}", t.mode).to_lowercase()));
    }
    let wild = id.strip_prefix("wild:")?;
    let h = view.sim.herds.horses().find(|h| h.id.to_string() == wild)?;
    let hp = format!("{:.0}/{:.0}", h.health.current(), h.health.max());
    Some((Some(hp), format!("{:?}", h.state).to_lowercase()))
}

/// The word for what the player rides: none, bike, horse, boat, car, train or raft.
fn riding_name(ctx: &Ctx) -> &'static str {
    match ctx.actors.riding {
        game::Riding::None => "none",
        game::Riding::Bike(_) => "bike",
        game::Riding::Horse(_) => "horse",
        game::Riding::Boat(_) | game::Riding::Raft(_) => "boat",
        game::Riding::Car(_) => "car",
        game::Riding::Train(_) => "train",
    }
}
