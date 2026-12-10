use super::*;

/// Clears the old world's state before a new or saved world loads. Returns the hit-feel settings.
pub(super) fn reset_world(
    audio: &mut AudioState,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    session: &mut SessionState,
) -> game::HitFeelConfig {
    actors.car_camera.deactivate();
    actors.open_trunk = None;
    audio.car_horn_cooldown = 0.0;
    audio.trunk_was_open = false;
    if let Some(a) = audio.audio.as_mut() {
        a.set_car_engine(false, 0.0);
    }
    // R86: bullet holes from the old world are gone.
    render.hole_fx.clear();
    render.wet.clear(); // R88: a new world starts dry
    world.physics = physics::PhysicsWorld::default();
    world.streamer = None;
    // V10 W5 W4C: the sewer runtime and its zombie dead map belong to the old world.
    world.sewers = None;
    world.sewers_zombies = None;
    // V10 W6 W4D: the mall runtime belongs to the old world too.
    world.mall = None;
    actors.zombies = None;
    actors.combat = None;
    actors.downed.reset();
    play.play = None;
    play.power = Default::default();
    // V10 W5 W7: the radio towers are rebuilt for the new world (their colliders went with the physics world)
    play.towers = Default::default();
    // V10 W5 B3: placed traps belong to the old world
    play.traps = Default::default();
    play.region_banner.reset();
    play.rescue = None;
    super::super::frame_team::reset(play);
    super::super::frame_guild::reset(play);
    actors.player_visual = None;
    actors.backpack_view = None;
    actors.player_ctrl = None;
    actors.camera_rig = None;
    actors.camp_npcs = None;
    actors.rescue_view = None;
    actors.gunsmith_world = Default::default();
    render.attachment_view = None;
    actors.camp_guards = None;
    actors.wildlife = None;
    actors.dogs = None;
    actors.horses = None;
    actors.team_models = None;
    actors.raider_models = None;
    play.raiders = None;
    actors.cars = None;
    actors.carts = None;
    actors.bikes = None;
    actors.riding = game::Riding::None;
    actors.car_solids = car_solid::ParkedCarSolids::default();
    actors.zombie_voices = Some(game::ZombieVoices::new(session.seed));
    let hf = game::HitFeelConfig::from_repo().unwrap_or_default();
    actors.hit_feel_cfg = hf;
    actors.hit_pause = game::HitPause::new();
    actors.melee_shake = game::MeleeShake::new();
    render.blood_pool = game::BloodPool::new(hf.blood_max_marks);
    render.blood_scratch.clear();
    world.poi_zombies = Some(game::PoiZombies::new(session.seed));
    world.trees = game::TreeFelling::new();
    world.trees.set_seed(session.seed as u64);
    world.falling.clear();
    play.skill_seen.clear();
    session.play_time = 0.0;
    if session.scene == "play" && !play.clock_frozen {
        play.clock = world::time::Clock::new();
        play.hour = play.clock.hour;
    }
    hf
}
