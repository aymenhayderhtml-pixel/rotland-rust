use super::*;

/// Sets up the player's rig, the pack models (zombies, animals, cars, horses, player visuals) and the camp's people.
#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_entities(
    gpu: &Gpu,
    hf: game::HitFeelConfig,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    session: &mut SessionState,
    world_gen: &WorldGenerator,
    camp: &world::SettlementSite,
) {
    if session.scene == "play" {
        let mut rig = CameraRig::new();
        let mut player = Player::new(actors.player);
        // Start facing where the camera looks (away from it), not toward it
        player.yaw = rig.yaw;
        actors.player_ctrl = Some(player);
        if session.test_first_person {
            rig.is_first_person = true;
        }
        actors.camera_rig = Some(rig);
    }

    if let Some(pack) = &render.pack {
        match game::zombie::ZombieDefs::load_default() {
            Ok(defs) => {
                let mut z = zombies::Zombies::new(&gpu.device, pack, defs);
                z.hit_flash_duration = hf.flash_duration_sec;
                actors.zombies = Some(z);
            }
            Err(e) => log::warn!("data/zombies.json: {e}"),
        }
        if session.scene == "play" {
            match wildlife::Wildlife::new(&gpu.device, pack, session.seed) {
                Ok(w) => actors.wildlife = Some(w),
                Err(e) => log::warn!("data/animals.json: {e}"),
            }
            match game::Cars::from_repo() {
                Ok(mut c) => {
                    c.seed = session.seed;
                    actors.cars = Some(c);
                    actors.car_solids = car_solid::ParkedCarSolids::from_pack(pack);
                    render.car_markers = crate::car_visuals::CarMarkers::from_pack(pack);
                    render.car_emissives = None;
                    render.car_smoke.clear();
                }
                Err(e) => log::warn!("data/vehicles.json: {e}"),
            }
            match game::Bikes::from_repo() {
                Ok(mut b) => {
                    b.seed = session.seed;
                    actors.bikes = Some(b);
                }
                Err(e) => log::warn!("data/motorbike.json: {e}"),
            }
            match dog_view::DogView::new(&gpu.device, pack) {
                Ok(d) => actors.dogs = Some(d),
                Err(e) => log::warn!("data/dog.json: {e}"),
            }
            match crate::horse_view::HorseView::new(&gpu.device, pack) {
                Ok(h) => actors.horses = Some(h),
                Err(e) => log::warn!("horse data: {e}"),
            }
            actors.team_models = Some(crate::companion_model::CompanionModels::new(&gpu.device, pack));
            actors.raider_models = Some(crate::raiders::RaiderModels::new(&gpu.device, pack));
            match play::PlayState::new(session.seed as u64) {
                Ok(state) => play.play = Some(state),
                Err(e) => log::warn!("play systems not loaded: {e}"),
            }
            // V3 W1: load the region data at world start (a broken file leaves region rules off)
            play.region_play =
                crate::region_play::RegionPlay::new(session.seed as u64, play.clock.day);
            // V10 P2: the profession kit, skill boost, traits and sandbox of a new game
            let new_game = session.new_game_setup.is_some();
            crate::profession_play::apply_new_game(play, session);
            // V10 P3: legacy file in the save folder; unlocked boons on a new game
            let save_dir = crate::app::bug_snapshot_glue::save_dir(session);
            let start_dog = crate::endgame::wire::on_world_start(play, &save_dir, new_game);
            // A starter dog boon spawns the dog beside the player when none exists yet.
            if start_dog
                && let Some(dv) = actors.dogs.as_mut()
                && !dv.sim.has_dog()
            {
                let yaw = actors.player_ctrl.as_ref().map_or(0.0, |p| p.yaw);
                let at = actors.player + game::yaw_right(yaw) * 2.0;
                let health = dv.sim.config.max_health;
                let name = dv.sim.config.default_name.clone();
                dv.sim.spawn_dog(
                    glam::Vec3::new(at.x, world_gen.height(at.x, at.z), at.z),
                    health,
                    game::DogMode::Follow,
                    &name,
                    play.clock.day,
                    game::DogGrowth::NO_START,
                );
            }
            let equipped_item = play.play.as_ref().and_then(|p| p.hotbar.equipped_item_id());
            let equipped_weapon = play.play.as_ref().and_then(|p| p.equipped_weapon());
            let is_gun = equipped_weapon.as_ref().is_some_and(|d| d.is_gun());
            let combat = combat::Combat::new(if is_gun { "" } else { equipped_item.unwrap_or("") });
            if is_gun
                && let Some(play_state) = play.play.as_mut()
            {
                play_state.gun = equipped_weapon.clone();
            }
            actors.combat = Some(combat);
            let weapon_model = equipped_weapon.as_ref().and_then(weapon_model_name);
            actors.player_visual = Some(player_visual::PlayerVisual::load(
                &gpu.device,
                pack,
                "human_player",
                weapon_model.as_deref(),
            ));
            actors.backpack_view =
                Some(crate::backpack_view::BackpackView::load(&gpu.device, pack));
            render.attachment_view =
                Some(crate::attachment_view::AttachmentView::new(&gpu.device, pack));
        }
    }
    // The camp's people (play scene)
    if let (Some(pack), true) = (&render.pack, session.scene == "play") {
        match game::CampLifeDirector::from_data_dir(camp.clone(), paths::repo_path("data")) {
            Ok(director) => {
                let roof = crate::rooftop_npcs::rooftop_people(world_gen);
                actors.camp_npcs = Some(camp_npcs::CampNpcs::new(&gpu.device, pack, director, roof))
            }
            Err(e) => log::warn!("camp life not loaded: {e}"),
        }
        match game::CampGuards::from_repo() {
            Ok(g) => actors.camp_guards = Some(g.with_camp_center(camp.center).with_seed(session.seed)),
            Err(e) => log::warn!("camp guards not loaded: {e}"),
        }
        actors.rescue_view = Some(crate::rescue_view::RescueView::new(&gpu.device, pack));
        actors.gunsmith_world = crate::gunsmith_play::GunsmithWorld::new(
            &gpu.device,
            pack,
            world_gen,
            &mut world.physics,
        );
    }
}
