//! Startup application of the dev test flags, run once after the world is initialized.

use engine::Gpu;

use crate::app::metro_flags::yaw_facing;
use super::wild_spawn::apply_wild_spawn;
use crate::app::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};
use crate::horse_ride::picture::{CamSide, RidePicture};
use game::horses::danger::HorseHealth;
use game::horses::{HorseCoat, HorseMode, TamedHorse};
use game::horses::ride::Gait;
use glam::{Vec2, Vec3};

use super::boat::{boat_flag_pose, BoatFlag};
use super::camp_pose::apply_camp_pose;
use super::gear::{apply_gunsmith_town, apply_team, apply_wear_and_mods, equip_test_weapon};
use super::horse::{horse_flag_pose, test_pose, HorseCam, HorseFlag, HorseFlagPose, HorseGait, HorseWeapon};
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
            // R53-08 picture: the weapon in hand for the saddle fight (pistol unless --horse-weapon says)
            if flag == HorseFlag::Fight {
                equip_test_weapon(render, world, actors, play, fight_weapon_id(session.test_flags.horse_weapon));
            }
        }
    }
    crate::storage_play::apply_storage_demo(session.test_flags.storage.as_ref(), actors, ui);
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
    if let Some(ws) = session.test_flags.wild_spawn.as_ref() {
        apply_wild_spawn(actors, world, ws);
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
    if let Some(pose) = session.test_flags.camp_pose {
        apply_camp_pose(gpu, render, world, actors, play, ui, session, pose);
    }
    // After the camp pose, so a test animal starts next to the player inside camp (R59-08)
    super::pen_setup::apply_pen_test_animals(world, actors, session);
    apply_noise_demo(actors, session);
    if let Some(frac) = session.test_flags.wall_hp_frac
        && let Some(p) = play.play.as_mut()
    {
        let max = p.camp.effects().wall_hp_max;
        p.camp.upgrades.wall_hp = max * frac;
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
    if let Some(flag) = session.test_flags.hit_feel {
        super::hit_feel::apply_hit_feel_flag(gpu, render, world, actors, play, ui, session, flag);
    }
    if let Some(flag) = session.test_flags.broken_loop {
        super::broken_loops::apply_broken_loop_flag(gpu, render, world, actors, play, session, flag);
        if flag == super::BrokenLoopFlag::Pins
            && let Some(hub) = ui.hub.as_mut()
        {
            hub.map_ui.zoom_index = super::broken_loops::PINS_MAP_ZOOM;
        }
    }
    if session.test_flags.mega_herd.is_some()
        && let (Some(world_gen), Some(play_state)) = (world.world_gen.clone(), play.play.as_mut())
        && let Some((xz, yaw)) = play_state.mega_herds.setup_approaching_pose(&world_gen, session.seed as u64)
    {
        teleport_player_and_stream(gpu, render, world, actors, session, xz, yaw);
    }
    if let Some(count) = session.test_flags.siege_count {
        super::siege_horde::apply_siege_horde(
            world,
            actors,
            play,
            count,
            session.test_flags.siege_focus,
            session.test_flags.siege_mode.as_deref(),
        );
    }
    if let Some(setup) = session.test_flags.breach.as_ref() {
        super::breach_scene::apply_breach_scene(world, actors, play, setup);
    }
    if session.test_flags.nav_view {
        ui.dev_panel.nav_paths = true;
    }
    if session.test_flags.nav_door_demo {
        super::nav_scene::apply_nav_door_demo(render, world, actors, play);
    } else if session.test_flags.nav_view {
        world.nav.warm_around(actors.player, 60.0, world.world_gen.as_deref(), &world.physics, &play.build_mode);
    }
}

/// `--boat=<spot>`: teleports to a lake picture spot (R49-01). Spawns no boat.
/// `--noise-demo`: one minimap ring of each kind near the player, aged 1 s so they show (R61-10).
fn apply_noise_demo(actors: &mut ActorsState, session: &SessionState) {
    if !session.test_flags.noise_demo {
        return;
    }
    let Some(p) = actors.player_ctrl.as_ref() else {
        return;
    };
    let player_xz = Vec2::new(p.position.x, p.position.z);
    actors.noise_rings.push_demo(player_xz);
    actors.noise_rings.tick(1.0);
    log::info!("--noise-demo: 3 rings");
}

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
    let ground_after = |x: f32, z: f32| world.height(x, z);
    // R53 hook: danger, hurt, dead (the tamed horse at the anchor, its health, the zombie)
    if matches!(flag, HorseFlag::Danger | HorseFlag::Hurt | HorseFlag::Dead) {
        apply_danger_pictures(flag, session.test_flags.horse_hp, &pose, actors, &ground_after);
    }
    // R52-07/R52-08 hook: ride, mount, gaits, solid, care (the plain spot until the riding code lands)
    if let Some(h) = actors.horses.as_mut() {
        h.reset_spots();
        // The pose is placed once the herds exist (R51-06b): the run starts on a real horse
        h.sim.tame.pending_pose = test_pose(flag);
        // --horse=ride: the scripted run's setup (R52-07a); fight (R53-08) rides too, with a weapon
        if matches!(flag, HorseFlag::Ride | HorseFlag::Fight) {
            h.ride_pending = Some(0.0);
        }
        // The ride pictures (R52-07b): the same setup, then a held gait or the middle of the mount
        if let Some(picture) = ride_picture_for(flag, session.test_flags.horse_gait, session.test_flags.horse_cam) {
            h.sim.ride_picture = Some(picture);
            h.ride_pending = Some(0.0);
        }
    }
}

/// Id of the tamed test horse in the R53 pictures (the offset the tame test uses for its test horse).
const DANGER_TEST_HORSE_ID: u64 = 1 << 50;
/// The zombie kind the `--horse=danger` picture spawns.
const DANGER_ZOMBIE_KIND: &str = "walker";
/// Metres from the horse to the zombie in `--horse=danger` (picture spot).
const DANGER_ZOMBIE_M: f32 = 8.0; // new: DECISIONS 2026-12-03 (R53-10 picture spot)
/// The second zombie of `--horse=hurt`, on the same side as the first (picture spot).
const HURT_SECOND_ZOMBIE_M: f32 = 9.5; // new: DECISIONS 2026-12-03 (R53-11 picture spot)
/// Horse health for `--horse=hurt` when `--horse-hp` is not given (picture spot).
const HURT_DEFAULT_HP: f32 = 25.0; // new: DECISIONS 2026-12-03 (R53-10 picture spot)

/// The item the `--horse=fight` picture holds: `--horse-weapon` (pistol by default).
pub(super) fn fight_weapon_id(weapon: Option<HorseWeapon>) -> &'static str {
    match weapon.unwrap_or(HorseWeapon::Pistol) {
        HorseWeapon::Pistol => "pistol",
        HorseWeapon::Knife => "knife",
        HorseWeapon::Bat => "bat",
        HorseWeapon::Spear => "spear",
    }
}

/// Sets up the R53 danger pictures: a waiting tamed horse at the plains anchor, with the health that
/// `hurt` or `dead` asks for (through the real rules), and one zombie 8 m from it for `danger`.
fn apply_danger_pictures(
    flag: HorseFlag,
    horse_hp: Option<f32>,
    pose: &HorseFlagPose,
    actors: &mut ActorsState,
    ground: &dyn Fn(f32, f32) -> f32,
) {
    let Some(h) = actors.horses.as_mut() else {
        return;
    };
    let anchor = pose.anchor_xz;
    let player = Vec2::new(pose.pos.x, pose.pos.z);
    // The player stands `back` from the anchor, and the horse faces the player
    let back = (player - anchor).normalize_or(Vec2::X);
    let sim = &mut h.sim;
    sim.tamed = Some(TamedHorse {
        id: DANGER_TEST_HORSE_ID,
        wild_uid: None,
        coat: HorseCoat::Bay,
        name: "Bay horse".to_string(),
        mode: HorseMode::Stay,
        position: Vec3::new(anchor.x, ground(anchor.x, anchor.y), anchor.y),
        yaw: yaw_facing(back),
        clip: "idle".to_string(),
        speed: 0.0,
    });
    sim.tamed_draw_clip = "idle".to_string();
    match flag {
        // The hit that takes the horse to its hp: the real rule starts the flee (the flee timer counts up)
        HorseFlag::Hurt => {
            let hp = horse_hp.unwrap_or(HURT_DEFAULT_HP);
            sim.danger = HorseHealth::new(&sim.danger_cfg);
            let _ = sim.danger.take_hit(sim.danger_cfg.max_health - hp, false, &sim.danger_cfg);
            sim.zombie_clear = false;
        }
        HorseFlag::Dead => {
            sim.danger = HorseHealth::new(&sim.danger_cfg);
            let max = sim.danger_cfg.max_health;
            let _ = sim.danger.take_hit(max, false, &sim.danger_cfg);
        }
        _ => {}
    }
    // Danger and hurt both have the zombies 8 m off (the hurt horse flees from them)
    if matches!(flag, HorseFlag::Danger | HorseFlag::Hurt)
        && let Some(z) = actors.zombies.as_mut()
    {
        let side = Vec2::new(-back.y, back.x);
        // Danger: one zombie on each side. Hurt: both on one side, so the flee runs across the view
        // (two zombies on opposite sides cancel out and the horse would not flee).
        let spots = if flag == HorseFlag::Hurt {
            [(side, DANGER_ZOMBIE_M), (side, HURT_SECOND_ZOMBIE_M)]
        } else {
            [(side, DANGER_ZOMBIE_M), (-side, DANGER_ZOMBIE_M)]
        };
        for (dir, metres) in spots {
            let at = anchor + dir * metres;
            z.spawn_kind(DANGER_ZOMBIE_KIND, Vec3::new(at.x, ground(at.x, at.y), at.y));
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
        // The saddle fight picture (R53-11): the close camera from the side, the front or the back
        HorseFlag::Fight => Some(RidePicture { gait, cam, mid_mount: false, solid: false }),
        _ => None,
    }
}
