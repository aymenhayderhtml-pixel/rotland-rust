//! World commands: `tp`, `time`, `give`, `spawn`, `equip`, `shot`. Most reuse the developer
//! panel's actions, so the game does the same thing as its own buttons.

use game::dev_panel::DEV_ZOMBIE_TYPES;
use glam::{Vec2, Vec3};

use super::commands::Ctx;
use super::parse::TpTarget;
use crate::dev_panel::actions::{apply_dev_actions, DevAction};

/// Most zombies one `spawn zombie` line may add.
const MAX_SPAWN: u32 = 20;

/// Runs one developer panel action now and turns its status text into a reply.
pub(super) fn apply(ctx: &mut Ctx, action: DevAction) -> String {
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
        TpTarget::Metro => match ctx.play.subway.stations().first() {
            Some(s) => s.entrances[0],
            None => return "ERR no metro in this world".to_string(),
        },
        TpTarget::Mine => match ctx.world.world_gen.as_ref().and_then(|w| w.mine_placement()) {
            Some(m) => Vec2::new(m.site.origin.x, m.site.origin.z),
            None => return "ERR no mine in this world".to_string(),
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
                // Region towns such as halden are territories, not world-gen towns
                None => match territories().into_iter().find(|(name, _)| name.eq_ignore_ascii_case(&id)) {
                    Some((_, c)) => c,
                    None => {
                        let keys: Vec<&str> = wgen.towns().iter().map(|t| t.key.as_str()).collect();
                        return format!("ERR no town {id} (towns: {})", keys.join(", "));
                    }
                },
            }
        }
    };
    // Riding: a bike is left first; a horse moves with the rider (its motion sets the rider's position each frame)
    if ctx.actors.riding.bike_id().is_some() {
        let left = super::cmd_mount::dismount(ctx);
        if left.starts_with("ERR") {
            return left;
        }
    }
    let ground = ctx.world.height(xz.x, xz.y);
    if let Some(horse) = ctx.actors.horses.as_mut().and_then(|v| v.sim.tamed.as_mut())
        && ctx.actors.riding.horse_id().is_some()
    {
        horse.position = Vec3::new(xz.x, ground, xz.y);
    }
    apply(ctx, DevAction::Teleport(Vec3::new(xz.x, 0.0, xz.y)))
}

pub fn time(ctx: &mut Ctx, hour: f32) -> String {
    apply(ctx, DevAction::SetTime(hour))
}

pub fn give(ctx: &mut Ctx, item: &str, count: u32) -> String {
    apply(ctx, DevAction::GiveItem { id: item.to_string(), count })
}

/// Removes items from the bag (all or nothing). Test helper: frees bag room for a `give`.
pub fn drop_item(ctx: &mut Ctx, item: &str, count: u32) -> String {
    let Some(ps) = ctx.play.play.as_mut() else {
        return "ERR play state not initialized".to_string();
    };
    if ps.inventory.remove(item, count) {
        format!("OK dropped {count} {item}")
    } else {
        format!("ERR not enough {item} in the bag")
    }
}

/// Queues one free base placement (`floor`, `wall`, `wall_door`, `door`, ...) at the aimed spot; `on` and `off` toggle build mode.
pub fn build(ctx: &mut Ctx, part: &str) -> String {
    if ctx.play.play.is_none() {
        return "ERR play state not initialized".to_string();
    }
    if part == "off" || part == "on" {
        ctx.play.build_mode.set_active(part == "on");
        return format!("OK build mode {part}");
    }
    if ctx.play.build_mode.request_ctl_place(part) {
        format!("OK build queued: {part} (aim at a spot in reach; placed on the next frame that is valid)")
    } else {
        format!("ERR unknown part: {part} (try floor, wall, wall_door, half_wall, stairs)")
    }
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

/// Takes the first bag item with this id into hand (the hotbar slot picks it up).
pub fn equip(ctx: &mut Ctx, item: &str) -> String {
    let Some(ps) = ctx.play.play.as_mut() else {
        return "ERR play state not initialized".to_string();
    };
    let Some(index) = ps.inventory.slots().iter().position(|s| s.as_ref().is_some_and(|st| st.item_id == item)) else {
        return format!("ERR no {item} in the bag (give it first)");
    };
    let Some(id) = ps.hotbar.equip_slot(index, &ps.inventory).map(str::to_string) else {
        return format!("ERR cannot equip {item}");
    };
    // The same hand change the hotbar keys make, so the model in hand changes too
    let change = ps.equipped_hand_change();
    crate::app::frame_input::apply_hand(change, ctx.render, ctx.play, ctx.actors, ctx.world);
    format!("OK equipped {id}")
}

/// Saves a picture of the next frame as `ctl-<name>.png` in the save folder of this run (default
/// name `shot`); the reply is its path. Names keep letters, digits, `_` and `-` only.
pub fn shot(ctx: &mut Ctx, name: Option<&str>) -> String {
    let name = name.unwrap_or("shot");
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return format!("ERR shot name: letters, digits, _ or - only (got {name})");
    }
    let dir = crate::app::bug_snapshot_glue::save_dir(ctx.session);
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join(format!("ctl-{name}.png"));
    ctx.session.snapshot_picture = Some(path.clone());
    format!("OK shot {}", path.display())
}
