use super::*;

/// `--horse=care` (R52-08 pictures, test only): the player stands 2 m in front of the horse dealer with
/// $300. `ROTLAND_CARE_SCENE` picks the rest: `dealer` (no horse yet), `feed` (a bought horse 2 m to the
/// player's right, two apples in the bag) or `saddle` (a bought horse and a saddle in the bag). The
/// purchases go through the real rules, so only the start spot and the wallet are set here.
pub(super) fn apply_care_scene(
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
