//! Startup application of the dev test flags, run once after the world is initialized.

use engine::Gpu;

use crate::app::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};
use crate::horse_ride::picture::{CamSide, RidePicture};
use game::horses::ride::Gait;

use super::boat::{boat_flag_pose, BoatFlag};
use super::gear::{apply_gunsmith_town, apply_team, apply_wear_and_mods};
use super::horse::{horse_flag_pose, test_pose, HorseCam, HorseFlag, HorseGait};
use super::metro_tp::apply_metro_tp;
use super::subway::apply_subway_flags;
use super::tunnel::apply_tunnel_flags;
use super::tp::{
    apply_biome_tp, apply_bridge_tp, apply_river_tp, apply_tp_rescue, apply_town_tp,
    apply_trailhead_tp, teleport_player_and_stream,
};

/// Applies startup dev flags (`--biome`, `--weather`, `--tp-rescue`, `--team`, `--gunsmith*`, `--wear`, `--mods`) after the world is initialized.
pub fn apply_startup(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
) {
    if let Some(biome) = session.test_flags.biome {
        apply_biome_tp(gpu, render, world, actors, session, biome);
    }
    if let Some(key) = session.test_flags.town.as_deref() {
        apply_town_tp(gpu, render, world, actors, session, key);
    }
    if let Some(key) = session.test_flags.metro.as_deref() {
        apply_metro_tp(gpu, render, world, actors, play, session, key);
    }
    if let Some(flag) = session.test_flags.boat {
        apply_boat_tp(gpu, render, world, actors, session, flag);
    }
    if let Some(flag) = session.test_flags.horse {
        if flag == HorseFlag::Care {
            apply_care_scene(gpu, render, world, actors, play, session);
        } else {
            apply_horse_tp(gpu, render, world, actors, session, flag);
        }
    }
    super::safehouse::apply_safehouse_flags(play, ui, session);
    apply_subway_flags(play, render, session);
    apply_tunnel_flags(play, render, session);
    if let Some(index) = session.test_flags.trailhead {
        apply_trailhead_tp(gpu, render, world, actors, session, index);
    }
    if let Some(index) = session.test_flags.bridge {
        apply_bridge_tp(gpu, render, world, actors, session, index);
    }
    if let Some(index) = session.test_flags.river {
        apply_river_tp(gpu, render, world, actors, session, index);
    }
    if let (Some(kind), Some(weather)) = (session.test_flags.weather, play.weather.as_mut()) {
        weather.force(kind);
    }
    if let Some(kind) = session.test_flags.spawn_zombie.as_deref()
        && let (Some(zombies), Some(pc)) = (actors.zombies.as_mut(), actors.player_ctrl.as_ref())
    {
        zombies.spawn_in_front_of_player(kind, pc.position, pc.yaw, &world.physics);
    }
    if session.test_flags.tp_rescue {
        apply_tp_rescue(gpu, render, world, actors, play, session);
    }
    if session.test_flags.team > 0 {
        apply_team(actors, play, session.test_flags.team);
    }
    apply_wear_and_mods(render, world, actors, play, session);
    if let Some(key) = session.test_flags.gunsmith_town.as_deref() {
        apply_gunsmith_town(gpu, render, world, actors, play, ui, session, key);
    } else if let Some(tab) = session.test_flags.gunsmith {
        let tier = play
            .play
            .as_ref()
            .map_or(0, |p| p.camp.upgrades.level(game::UpgradeLine::Gunsmith));
        ui.gunsmith = Some(crate::gunsmith_play::GunsmithSession::new(
            tab,
            game::ShopKind::Camp { tier },
            None,
        ));
        ui.cursor_captured = false;
    }
    if session.test_flags.nvg
        && let Some(play_state) = play.play.as_mut()
    {
        play_state.inventory.add(game::BATTERY_ITEM, 2);
        play_state
            .night_vision
            .toggle(&mut play_state.inventory, &play_state.boosts_cfg.night_vision);
        play_state.hotbar.on_inventory_changed(&play_state.inventory);
    }
    if session.test_flags.map && ui.gunsmith.is_none() && ui.hub.is_none() {
        ui.hub = Some(crate::hub_ui::HubUiState::new(
            crate::hub_ui::HubScreen::Tab(crate::hub_ui::HubTab::Map),
        ));
        ui.cursor_captured = false;
    }
}

/// `--boat=<spot>`: teleports to a lake picture spot (R49-01). Spawns no boat.
fn apply_boat_tp(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    session: &SessionState,
    flag: BoatFlag,
) {
    // The river boat (R50-08) has its own pose: the bank beside it, or seated in it
    if matches!(flag, BoatFlag::River | BoatFlag::RiverRow) {
        super::river_flags::apply_river_flag(gpu, render, world, actors, session, flag);
        return;
    }
    let Some(world_gen) = world.world_gen.clone() else {
        return;
    };
    let Some(lake) = world_gen.lake() else {
        log::warn!("--boat={}: this world has no lake", flag.key());
        return;
    };
    let ground = |x: f32, z: f32| {
        world
            .physics
            .ground_height(x, z)
            .unwrap_or_else(|| world.height(x, z))
    };
    if flag.is_island_spot() && lake.island.is_none() {
        log::warn!(
            "--boat={}: the lake island is not built yet, using the dock pose",
            flag.key()
        );
    }
    let Some(pose) = boat_flag_pose(lake, flag, &ground) else {
        log::warn!("--boat={}: the lake has no dock", flag.key());
        return;
    };
    log::info!(
        "--boat={}: player at ({:.1}, {:.1}, {:.1}), yaw {:.2}",
        flag.key(),
        pose.pos.x,
        pose.pos.y,
        pose.pos.z,
        pose.yaw
    );
    let xz = glam::Vec2::new(pose.pos.x, pose.pos.z);
    teleport_player_and_stream(gpu, render, world, actors, session, xz, pose.yaw);
    match flag {
        // Seated in the first boat, so the rowing pose and camera show
        BoatFlag::Rowing => seat_in_first_boat(lake, actors),
        // The trip: frame_rider gets the rower in at the dock and steers to the far shore
        BoatFlag::Trip => {
            if let Some(bw) = actors.boats.as_mut() {
                bw.trip = true;
            }
        }
        // The repaired motor boat afloat, the player seated in it (full tank, or no fuel) (R50-06b1)
        BoatFlag::Motor | BoatFlag::MotorOut => {
            if let (Some(bw), Some(pl)) = (actors.boats.as_mut(), actors.player_ctrl.as_mut()) {
                crate::boat_world::motor_rider::seat_for_flag(
                    lake,
                    bw,
                    &mut actors.riding,
                    pl,
                    flag == BoatFlag::Motor,
                );
            }
        }
        // The motor trip (R50-06b2): seated with a full tank, then frame_rider steers the keys
        BoatFlag::MotorTrip => {
            if let (Some(bw), Some(pl)) = (actors.boats.as_mut(), actors.player_ctrl.as_mut()) {
                crate::boat_world::motor_rider::seat_for_flag(lake, bw, &mut actors.riding, pl, true);
                bw.trip = true;
            }
        }
        BoatFlag::Dock
        | BoatFlag::GetOut
        | BoatFlag::Shore
        | BoatFlag::Wade
        | BoatFlag::MotorWreck
        | BoatFlag::Island
        | BoatFlag::Wreck
        | BoatFlag::River
        | BoatFlag::RiverRow => {}
    }
}

/// Puts the player in the first boat's seat, riding it (test flag `--boat=rowing`).
fn seat_in_first_boat(lake: &world::LakeLayout, actors: &mut ActorsState) {
    let Some(boat) = actors.boats.as_ref().and_then(|bw| bw.boats.first().cloned()) else {
        return;
    };
    let cfg = actors.boats.as_ref().map(|bw| *bw.cfg()).unwrap_or_default();
    if let Some(p) = actors.player_ctrl.as_mut() {
        p.position = crate::boat_ride::seat_position(&boat, &cfg, game::boats::float_y(lake));
        p.yaw = crate::boat_ride::rower_yaw(&boat);
        p.velocity = glam::Vec3::ZERO;
    }
    actors.riding = game::Riding::Boat(boat.id);
}

/// `--horse=care` (R52-08 pictures, test only): the player stands 2 m in front of the horse dealer with
/// $300. `ROTLAND_CARE_SCENE` picks the rest: `dealer` (no horse yet), `feed` (a bought horse 2 m to the
/// player's right, two apples in the bag) or `saddle` (a bought horse and a saddle in the bag). The
/// purchases go through the real rules, so only the start spot and the wallet are set here.
fn apply_care_scene(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    session: &SessionState,
) {
    let Some(wgen) = world.world_gen.clone() else {
        return;
    };
    let Some(place) = crate::horse_care_play::dealer_places(&wgen).into_iter().next() else {
        log::warn!("--horse=care: no town with a horse dealer");
        return;
    };
    let scene = std::env::var("ROTLAND_CARE_SCENE").unwrap_or_else(|_| "dealer".to_string());
    // Stand 2 m in front of the dealer, facing it (forward = (-sin yaw, -cos yaw), AGENTS rule 7)
    let fwd = glam::Vec2::new(-place.yaw.sin(), -place.yaw.cos());
    let stand = glam::Vec2::new(place.position.x, place.position.z) + fwd * 2.0;
    let yaw = fwd.x.atan2(fwd.y);
    teleport_player_and_stream(gpu, render, world, actors, session, stand, yaw);
    log::info!("--horse=care: scene {scene}, player at ({:.1}, {:.1}), dealer yaw {:.2}", stand.x, stand.y, place.yaw);
    let Some(ps) = play.play.as_mut() else {
        return;
    };
    ps.camp.wallet = game::economy::Wallet::new(300);
    if scene == "dealer" {
        return;
    }
    let Some(view) = actors.horses.as_mut() else {
        return;
    };
    // The horse 2 m to the player's right (the player faces the dealer)
    let right = glam::Vec2::new(-fwd.y, fwd.x);
    let at = stand + right * 2.0;
    let spot = glam::Vec3::new(at.x, world.height(at.x, at.y), at.y);
    let ground = |x: f32, z: f32| world.height(x, z);
    let solids = crate::horse_care_play::HorseGround { wgen: &wgen, physics: &world.physics, ground: &ground };
    match crate::horse_care_play::buy_dealer_horse(&mut view.sim, &mut ps.camp.wallet, spot, yaw, 0, &solids) {
        Ok(text) => log::info!("--horse=care: {text}"),
        Err(e) => log::warn!("--horse=care: {e}"),
    }
    if scene == "feed" {
        ps.inventory.add("apple", 2);
    }
    if scene == "saddle" {
        let _ = crate::horse_care_play::buy_dealer_saddle(&view.sim, &mut ps.camp.wallet, &mut ps.inventory);
    }
}

/// `--horse=<spot>`: teleports to a plains horse picture spot (R51-04).
fn apply_horse_tp(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    session: &SessionState,
    flag: HorseFlag,
) {
    let Some(world_gen) = world.world_gen.clone() else {
        return;
    };
    let ground = |x: f32, z: f32| {
        world
            .physics
            .ground_height(x, z)
            .unwrap_or_else(|| world.height(x, z))
    };
    // --horse=home: the start 40 m outside the camp's real gate, and the walk in (R51-06b)
    if flag == HorseFlag::Home {
        let Some(route) = crate::horse_tame_play::run::home_route(&world_gen, &ground) else {
            log::warn!("--horse=home: no camp found");
            return;
        };
        log::info!("--horse=home: start ({:.1}, {:.1}, {:.1}), gate and camp centre {:?}", route.start.x, route.start.y, route.start.z, route.waypoints);
        teleport_player_and_stream(gpu, render, world, actors, session, glam::Vec2::new(route.start.x, route.start.z), route.yaw);
        let ground_after = |x: f32, z: f32| world.height(x, z);
        if let Some(h) = actors.horses.as_mut() {
            h.reset_spots();
            crate::horse_tame_play::run::start_home(&mut h.sim, &route, &ground_after);
        }
        return;
    }
    let Some(pose) = horse_flag_pose(&world_gen, flag, &ground) else {
        log::warn!("--horse={}: no suitable plains anchor found", flag.key());
        return;
    };
    log::info!(
        "--horse={}: player at ({:.1}, {:.1}, {:.1}), yaw {:.2}, anchor ({:.1}, {:.1})",
        flag.key(),
        pose.pos.x,
        pose.pos.y,
        pose.pos.z,
        pose.yaw,
        pose.anchor_xz.x,
        pose.anchor_xz.y
    );
    let xz = glam::Vec2::new(pose.pos.x, pose.pos.z);
    // The coats line up across the view from the player's spot to the anchor (before the teleport,
    // while the ground closure still borrows the world)
    if let Some(h) = actors.horses.as_mut()
        && flag == HorseFlag::Coats
    {
        h.spawn_pose_coats(pose.anchor_xz, pose.anchor_xz - xz, &ground);
    }
    if let Some(h) = actors.horses.as_mut()
        && flag == HorseFlag::Clips
    {
        h.spawn_pose_clips(pose.anchor_xz, pose.anchor_xz - xz, &ground);
    }
    teleport_player_and_stream(gpu, render, world, actors, session, xz, pose.yaw);
    // R53-06/R53-07/R53-08 hook: danger, hurt, dead, fight (the plain spot until the danger code lands)
    // R52-07/R52-08 hook: ride, mount, gaits, solid, care (the plain spot until the riding code lands)
    if let Some(h) = actors.horses.as_mut() {
        h.reset_spots();
        // The pose is placed once the herds exist (R51-06b): the run starts on a real horse
        h.sim.tame.pending_pose = test_pose(flag);
        // --horse=ride: the scripted run's setup (R52-07a)
        if flag == HorseFlag::Ride {
            h.ride_pending = Some(0.0);
        }
        // The ride pictures (R52-07b): the same setup, then a held gait or the middle of the mount
        if let Some(picture) = ride_picture_for(flag, session.test_flags.horse_gait, session.test_flags.horse_cam) {
            h.sim.ride_picture = Some(picture);
            h.ride_pending = Some(0.0);
        }
    }
}

/// The picture a `--horse=` flag holds (R52-07b): `gaits` rides one gait from one camera side,
/// `mount` stops in the middle of the mount. Other flags have no ride picture.
fn ride_picture_for(flag: HorseFlag, gait: Option<HorseGait>, cam: Option<HorseCam>) -> Option<RidePicture> {
    let cam = match cam.unwrap_or_default() {
        HorseCam::Side => CamSide::Side,
        HorseCam::Front => CamSide::Front,
        HorseCam::Back => CamSide::Back,
    };
    // The solid picture trots at the fence unless a gait is asked for (R52-10)
    let gait = match (gait, flag) {
        (None, HorseFlag::Solid) => Gait::Trot,
        (gait, _) => match gait.unwrap_or_default() {
            HorseGait::Idle => Gait::Idle,
            HorseGait::Walk => Gait::Walk,
            HorseGait::Trot => Gait::Trot,
            HorseGait::Gallop => Gait::Gallop,
        },
    };
    match flag {
        HorseFlag::Gaits => Some(RidePicture { gait, cam, mid_mount: false, solid: false }),
        HorseFlag::Mount => Some(RidePicture { gait: Gait::Idle, cam, mid_mount: true, solid: false }),
        HorseFlag::Solid => Some(RidePicture { gait, cam, mid_mount: false, solid: true }),
        _ => None,
    }
}
