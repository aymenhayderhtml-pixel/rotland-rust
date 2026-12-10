use super::*;
use crate::app::test_flags::TrainFlag;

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
    apply_travel_flags(gpu, render, world, actors, play, session);
    apply_place_flags(gpu, render, world, actors, play, ui, session);
    apply_camp_ui_flags(gpu, render, world, actors, play, ui, session);
    apply_herd_nav_flags(gpu, render, world, actors, play, ui, session);
}

/// Teleports into a biome, town, metro spot, boat or horse scene.
fn apply_travel_flags(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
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
    if let Some(key) = session.test_flags.mine.as_deref() {
        crate::app::test_flags::mine::apply_mine_tp(gpu, render, world, actors, session, key);
    }
    if let Some(key) = session.test_flags.hospital.as_deref() {
        super::super::hospital::apply_hospital_tp(gpu, render, world, actors, session, key);
    }
    if let Some(key) = session.test_flags.mall.as_deref() {
        super::super::mall::apply_mall_tp(gpu, render, world, actors, session, key);
    }
    if let Some(key) = session.test_flags.bunker.as_deref() {
        crate::app::test_flags::bunker::apply_bunker_tp(gpu, render, world, actors, session, key);
    }
    if let Some(key) = session.test_flags.sewers.as_deref() {
        crate::app::test_flags::sewers::apply_sewers_tp(gpu, render, world, actors, session, key);
    }
    if session.test_flags.mine_shop.is_some()
        && let Some((xz, yaw)) = play.mine_shop.stand_pose_for_scene()
    {
        teleport_player_and_stream(gpu, render, world, actors, session, xz, yaw);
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
    if let Some(flag) = session.test_flags.train {
        apply_train_tp(gpu, render, world, actors, session, flag);
    }
}

/// R101 pictures: stand on the first station platform, or ride toward the next stop.
fn apply_train_tp(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    session: &SessionState,
    flag: TrainFlag,
) {
    let Some(wgen) = world.world_gen.clone() else {
        return;
    };
    let Some(st) = wgen.rail().stations().first().cloned() else {
        log::warn!("--train={}: this world has no rail stations", flag.key());
        return;
    };
    let at = if flag == TrainFlag::Ride {
        let off = world::RailData::load().map(|d| d.platform_offset_m).unwrap_or(5.0);
        st.pos + st.inward * off
    } else {
        // Stand near one end of the platform, looking back along it at the train.
        let tp = wgen.rail().point_at(st.s);
        let off = world::RailData::load().map(|d| d.platform_offset_m).unwrap_or(5.0);
        st.pos + st.inward * off + tp.tangent * 5.0
    };
    let yaw = if flag == TrainFlag::Ride {
        st.yaw
    } else {
        let tp = wgen.rail().point_at(st.s);
        world::math::yaw_facing(-tp.tangent)
    };
    teleport_player_and_stream(gpu, render, world, actors, session, at, yaw);
    if flag == TrainFlag::Ride
        && let Some(train) = actors.train.as_mut()
    {
        let dest = 1 % wgen.rail().stations().len();
        if train.state.board(0, dest, wgen.rail()) {
            actors.riding = game::Riding::Train(crate::train_play::TRAIN_ID.to_string());
        }
    }
}

/// Storage, safehouse, subway/tunnel/trail/bridge/river, weather, spawns and team/gear setup.
fn apply_place_flags(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
) {
    crate::storage_play::apply_storage_demo(session.test_flags.storage.as_ref(), actors, ui);
    super::super::safehouse::apply_safehouse_flags(play, ui, session);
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
}

/// Camp pose, pen animals, noise, wall health, night vision, map and hit feel / broken loop poses.
fn apply_camp_ui_flags(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
) {
    if let Some(pose) = session.test_flags.camp_pose {
        apply_camp_pose(gpu, render, world, actors, play, ui, session, pose);
    }
    // After the camp pose, so a test animal starts next to the player inside camp (R59-08)
    super::super::pen_setup::apply_pen_test_animals(world, actors, session);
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
    if session.test_flags.map && ui.gunsmith.is_none() && ui.mine_shop.is_none() && ui.hub.is_none() {
        ui.hub = Some(crate::hub_ui::HubUiState::new(
            crate::hub_ui::HubScreen::Tab(crate::hub_ui::HubTab::Map),
        ));
        ui.cursor_captured = false;
    }
    if session.test_flags.mine_shop == Some(super::super::MineShopFlag::Open) {
        ui.mine_shop = Some(rotland_ui::shop_ui::MineShopUiState::default());
        ui.cursor_captured = false;
    }
    if let Some(flag) = session.test_flags.hit_feel {
        super::super::hit_feel::apply_hit_feel_flag(gpu, render, world, actors, play, ui, session, flag);
    }
    if let Some(flag) = session.test_flags.broken_loop {
        super::super::broken_loops::apply_broken_loop_flag(gpu, render, world, actors, play, session, flag);
        if flag == super::super::BrokenLoopFlag::Pins
            && let Some(hub) = ui.hub.as_mut()
        {
            hub.map_ui.zoom_index = super::super::broken_loops::PINS_MAP_ZOOM;
        }
    }
}

/// Mega herd, siege, breach and nav demo poses.
fn apply_herd_nav_flags(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
) {
    if session.test_flags.mega_herd.is_some()
        && let (Some(world_gen), Some(play_state)) = (world.world_gen.clone(), play.play.as_mut())
        && let Some((xz, yaw)) = play_state.mega_herds.setup_approaching_pose(&world_gen, session.seed as u64)
    {
        teleport_player_and_stream(gpu, render, world, actors, session, xz, yaw);
    }
    if let Some(count) = session.test_flags.siege_count {
        super::super::siege_horde::apply_siege_horde(
            world,
            actors,
            play,
            count,
            session.test_flags.siege_focus,
            session.test_flags.siege_mode.as_deref(),
        );
    }
    if let Some(setup) = session.test_flags.breach.as_ref() {
        super::super::breach_scene::apply_breach_scene(world, actors, play, setup);
    }
    if session.test_flags.nav_view {
        ui.dev_panel.nav_paths = true;
    }
    if session.test_flags.nav_door_demo {
        super::super::nav_scene::apply_nav_door_demo(render, world, actors, play);
    } else if session.test_flags.nav_view {
        world.nav.warm_around(actors.player, 60.0, world.world_gen.as_deref(), &world.physics, &play.build_mode);
    }
}
