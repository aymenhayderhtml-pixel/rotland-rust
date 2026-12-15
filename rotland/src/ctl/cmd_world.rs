//! World commands: `tp`, `time`, `give`, `spawn`, `ride`, `equip`, `shot`. Most reuse the developer
//! panel's actions, so the game does the same thing as its own buttons.

use game::dev_panel::DEV_ZOMBIE_TYPES;
use glam::{Vec2, Vec3};

use super::commands::Ctx;
use super::parse::TpTarget;
use crate::dev_panel::actions::{apply_dev_actions, DevAction};
use crate::dev_panel::horse_spots::horse_spots;

/// Most zombies one `spawn zombie` line may add.
const MAX_SPAWN: u32 = 20;

/// Runs one developer panel action now and turns its status text into a reply.
fn apply(ctx: &mut Ctx, action: DevAction) -> String {
    ctx.ui.dev_panel.status_msg = None;
    apply_dev_actions(std::slice::from_ref(&action), &mut ctx.ui.dev_panel, ctx.world, ctx.actors, ctx.play, ctx.session);
    reply(ctx.ui.dev_panel.status_msg.take())
}

/// The game's status text as a reply: `OK <text>`, or `ERR <text>` for the failure messages.
fn reply(msg: Option<String>) -> String {
    match msg {
        Some(m) if ["Failed", "Could not", "not initialized"].iter().any(|bad| m.contains(bad)) => format!("ERR {m}"),
        Some(m) => format!("OK {m}"),
        None => "ERR no reply from the game".to_string(),
    }
}

/// The territory centres from `data/region.json` as (id, centre in metres x,z).
pub fn territories() -> Vec<(String, Vec2)> {
    let path = paths::repo_path("data/region.json");
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { return Vec::new() };
    v["territories"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| {
            let id = t["id"].as_str()?;
            let c = t["center"].as_array()?;
            Some((id.to_string(), Vec2::new(c.first()?.as_f64()? as f32, c.get(1)?.as_f64()? as f32)))
        })
        .collect()
}

/// The id of the territory whose centre is nearest to `p`.
pub fn nearest_territory(p: Vec3) -> Option<String> {
    let here = Vec2::new(p.x, p.z);
    territories()
        .into_iter()
        .min_by(|a, b| a.1.distance_squared(here).total_cmp(&b.1.distance_squared(here)))
        .map(|(id, _)| id)
}

pub fn tp(ctx: &mut Ctx, target: TpTarget) -> String {
    let xz = match target {
        TpTarget::Xz(x, z) => Vec2::new(x, z),
        TpTarget::Territory(id) => match territories().into_iter().find(|(name, _)| *name == id) {
            Some((_, c)) => c,
            None => return format!("ERR no territory {id} (ids are in data/region.json)"),
        },
        TpTarget::Town(id) => {
            let Some(wgen) = ctx.world.world_gen.clone() else {
                return "ERR world not loaded yet".to_string();
            };
            let found = wgen
                .towns()
                .iter()
                .find(|t| t.key.eq_ignore_ascii_case(&id) || t.name.eq_ignore_ascii_case(&id));
            match found {
                Some(t) => t.center,
                None => return format!("ERR no town {id}"),
            }
        }
    };
    apply(ctx, DevAction::Teleport(Vec3::new(xz.x, 0.0, xz.y)))
}

pub fn time(ctx: &mut Ctx, hour: f32) -> String {
    apply(ctx, DevAction::SetTime(hour))
}

pub fn give(ctx: &mut Ctx, item: &str, count: u32) -> String {
    apply(ctx, DevAction::GiveItem { id: item.to_string(), count })
}

pub fn spawn_zombies(ctx: &mut Ctx, n: u32) -> String {
    let kind = DEV_ZOMBIE_TYPES[0].to_string();
    let mut last = "ERR nothing spawned".to_string();
    for _ in 0..n.clamp(1, MAX_SPAWN) {
        last = apply(ctx, DevAction::SpawnZombie(kind.clone()));
        if last.starts_with("ERR") {
            break;
        }
    }
    last
}

/// `ride horse`: teleports the player to the horse ride spot. It does not tame or mount a horse yet:
/// the scripted ride setup (`horse_ride::drive`) would start the test run and end the game.
pub fn ride(ctx: &mut Ctx, kind: &str) -> String {
    if kind != "horse" {
        return format!("ERR ride {kind}: only horse works for now");
    }
    let Some(spot) = horse_spots(ctx.world).into_iter().find(|s| s.label == "Ride pose") else {
        return "ERR no horse spot (world not loaded yet)".to_string();
    };
    let at = apply(ctx, DevAction::TeleportPose { pos: spot.pos, yaw: spot.yaw, y: None });
    if at.starts_with("ERR") {
        return at;
    }
    format!("OK at horse ride spot {:.1} {:.1} {:.1} (not mounted: tame a horse first)", spot.pos.x, spot.pos.y, spot.pos.z)
}

/// Takes the first bag item with this id into hand (the hotbar slot picks it up).
pub fn equip(ctx: &mut Ctx, item: &str) -> String {
    let Some(ps) = ctx.play.play.as_mut() else {
        return "ERR play state not initialized".to_string();
    };
    let Some(index) = ps.inventory.slots().iter().position(|s| s.as_ref().is_some_and(|st| st.item_id == item)) else {
        return format!("ERR no {item} in the bag (give it first)");
    };
    match ps.hotbar.equip_slot(index, &ps.inventory) {
        Some(id) => format!("OK equipped {id}"),
        None => format!("ERR cannot equip {item}"),
    }
}

/// Saves a picture of the next frame in the save folder of this run; the reply is its path.
pub fn shot(ctx: &mut Ctx) -> String {
    let dir = crate::app::bug_snapshot_glue::save_dir(ctx.session);
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("ctl-shot.png");
    ctx.session.snapshot_picture = Some(path.clone());
    format!("OK shot {}", path.display())
}
