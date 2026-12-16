//! `ride` and `dismount`: the same code the E key uses. A bike is entered with `Bikes::try_enter`
//! and left with `Bikes::dismount`. A horse gets a saddle and a tamed horse when there is none,
//! then `request_mount` / `request_dismount` start the mount (the horse code finishes it).

use game::horses::{HorseCoat, HorseMode, TamedHorse};
use glam::Vec3;

use super::cmd_world::apply;
use super::commands::Ctx;
use crate::dev_panel::actions::DevAction;

/// Id of the horse that `ride horse` makes when the player has none (outside the wild herd ids).
const CTL_HORSE_ID: u64 = 4_000_000_010;
/// Bike id that `ride bike` makes when no bike is in the world.
const CTL_BIKE_ID: &str = "ctl_bike";
/// How far beside a bike the player stands to get on.
const SIDE_M: f32 = 1.5;

/// `ride bike|motorbike|horse|cart`: the bike is the only motorbike in the game.
pub fn ride(ctx: &mut Ctx, kind: &str) -> String {
    match kind {
        "bike" | "motorbike" => ride_bike(ctx),
        "horse" => ride_horse(ctx),
        "cart" => grab_cart(ctx),
        other => format!("ERR ride {other}: use bike, motorbike, horse or cart"),
    }
}

/// `dismount`: gets off the bike or the horse, the same as E.
pub fn dismount(ctx: &mut Ctx) -> String {
    if let Some(cart) = ctx.actors.carts.as_mut().and_then(|c| c.carts_mut().hand_mut())
        && cart.grabbed
    {
        cart.grabbed = false;
        return format!("OK let go of cart at {:.1} {:.1}", cart.pos.x, cart.pos.y);
    }
    if ctx.actors.riding.bike_id().is_some() {
        return dismount_bike(ctx);
    }
    let Some(view) = ctx.actors.horses.as_mut() else {
        return "ERR not riding".to_string();
    };
    if ctx.actors.riding.horse_id().is_none() {
        return "ERR not riding".to_string();
    }
    match crate::horse_ride::mount::request_dismount(&mut view.sim) {
        Ok(()) => "OK dismounting horse".to_string(),
        Err(e) => format!("ERR {e}"),
    }
}

/// `ride cart`: puts the hand cart behind the player (pulled position) and grabs it, like a tap of E.
fn grab_cart(ctx: &mut Ctx) -> String {
    if !ctx.actors.riding.is_none() {
        return "ERR get off first (dismount)".to_string();
    }
    let Some((pos, yaw)) = ctx.actors.player_ctrl.as_ref().map(|p| (p.position, p.yaw)) else {
        return "ERR no player".to_string();
    };
    let Some(play) = ctx.actors.carts.as_mut() else {
        return "ERR no cart system".to_string();
    };
    let back = play.config().hand_pull_distance_m;
    let Some(cart) = play.carts_mut().hand_mut() else {
        return "ERR no hand cart".to_string();
    };
    let at = glam::Vec2::new(pos.x, pos.z) - game::carts::yaw_forward(yaw) * back;
    cart.pos = at;
    cart.yaw = yaw;
    cart.grabbed = true;
    format!("OK riding cart at {:.1} {:.1}", at.x, at.y)
}

fn ride_bike(ctx: &mut Ctx) -> String {
    if ctx.actors.riding.bike_id().is_some() {
        return "OK already riding a bike".to_string();
    }
    let player = ctx.actors.player;
    let Some(bikes) = ctx.actors.bikes.as_mut() else {
        return "ERR no bike system".to_string();
    };
    // The nearest working bike; with none in the world, a new one 2.5 m in front of the player
    let nearest = bikes
        .live()
        .filter(|b| !b.condition.is_wrecked())
        .min_by(|a, b| player.distance(a.position()).total_cmp(&player.distance(b.position())))
        .map(|b| (b.id.clone(), b.position(), b.yaw()));
    let (id, bike_pos, bike_yaw) = match nearest {
        Some(found) => found,
        None => {
            let cfg = bikes.config.clone();
            let yaw = ctx.actors.player_ctrl.as_ref().map_or(0.0, |c| c.yaw);
            let at = player + Vec3::new(-yaw.sin(), 0.0, -yaw.cos()) * 2.5;
            let bike = bikes.spawn_bike(
                CTL_BIKE_ID,
                cfg.spawn_paint(0),
                at,
                yaw,
                cfg.fuel_litres * cfg.spawn.fuel_fraction,
                cfg.health,
            );
            (CTL_BIKE_ID.to_string(), bike.position(), bike.yaw())
        }
    };
    // Stand beside the bike, facing it, then get on with the game's own rule
    let right = Vec3::new(bike_yaw.cos(), 0.0, -bike_yaw.sin());
    let stand = bike_pos + right * SIDE_M;
    let to_bike = (bike_pos - stand).normalize_or_zero();
    let face_yaw = (-to_bike.x).atan2(-to_bike.z);
    let at = apply(ctx, DevAction::TeleportPose { pos: stand, yaw: face_yaw, y: None });
    if at.starts_with("ERR") {
        return at;
    }
    let Some(bikes) = ctx.actors.bikes.as_mut() else {
        return "ERR no bike system".to_string();
    };
    let Some(entered) = bikes.try_enter(stand, to_bike) else {
        return format!("ERR cannot get on {id} (wrecked, or already ridden)");
    };
    ctx.actors.riding = game::Riding::Bike(entered.clone());
    ctx.actors.car_camera.activate();
    format!("OK riding {entered} (speed 0 km/h)")
}

fn dismount_bike(ctx: &mut Ctx) -> String {
    let Some(bikes) = ctx.actors.bikes.as_mut() else {
        return "ERR no bike system".to_string();
    };
    let world = &*ctx.world;
    let Some((_, spot)) = bikes.dismount(|x, z| world.height(x, z)) else {
        return "ERR cannot get off here".to_string();
    };
    ctx.actors.riding = game::Riding::None;
    if let Some(p) = ctx.actors.player_ctrl.as_mut() {
        p.position = spot + Vec3::Y * 0.1;
        p.velocity = Vec3::ZERO;
    }
    ctx.actors.car_camera.deactivate();
    format!("OK got off at {:.1} {:.1} {:.1}", spot.x, spot.y, spot.z)
}

fn ride_horse(ctx: &mut Ctx) -> String {
    if ctx.actors.riding.horse_id().is_some() {
        return "OK already riding a horse".to_string();
    }
    let player = ctx.actors.player;
    let Some(view) = ctx.actors.horses.as_mut() else {
        return "ERR no horse system".to_string();
    };
    let sim = &mut view.sim;
    // No tamed horse: a saddled one stands 1.5 m east of the player (as the storage test does)
    if sim.tamed.is_none() {
        sim.care.saddled = true;
        sim.tamed = Some(TamedHorse {
            id: CTL_HORSE_ID,
            wild_uid: None,
            coat: HorseCoat::Bay,
            name: "Bay horse".to_string(),
            mode: HorseMode::Stay,
            position: player + Vec3::X * SIDE_M,
            yaw: 0.0,
            clip: "idle".to_string(),
            speed: 0.0,
        });
        sim.tamed_draw_clip = "idle".to_string();
    }
    let dist = sim.tamed.as_ref().map_or(f32::INFINITY, |t| t.position.distance(player));
    match crate::horse_ride::mount::request_mount(sim, dist) {
        Ok(()) => format!("OK mounting horse, {dist:.1} m away (saddled: {})", sim.care.saddled),
        Err(e) => format!("ERR {e}"),
    }
}
