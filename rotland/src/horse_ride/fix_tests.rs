//! Tests for the R52-10 fix pass: the E order through the real press code, the saddling pause, the
//! bought horse's spot, the hungry gallop, the dealer's props and the two pictures. Names contain `ride_fix`.

use game::Inventory;
use game::Player;
use game::economy::Wallet;
use game::horses::care::SADDLE_ITEM;
use game::horses::ride::Gait;
use glam::Vec3;
use physics::PhysicsWorld;
use world::WorldGenerator;
use world::towns::horse_dealer::HorseDealerPlace;

use super::motion::{RideEvent, RideWorld, frame_ride};
use super::mount::RidePhase;
use super::picture::controls_for;
use super::solid_scene::solid_scenery;
use super::tests::sim_with_horse;
use crate::gunsmith_play::{DealerProp, dealer_figure_shapes, dealer_prop_place, dealer_props};
use crate::horse_care_play::{HorseGround, TamedAction, buy_dealer_horse, tamed_e, tamed_prompt_for};
use crate::horse_tame_play::follow::purchase_spot;

fn world() -> WorldGenerator {
    WorldGenerator::from_data_dir(42, paths::repo_path("data")).expect("world generator loads")
}

/// A box with the eight corners of `min`..`max`, as a collider's points.
fn box_points(min: Vec3, max: Vec3) -> Vec<[f32; 3]> {
    let mut pts = Vec::new();
    for &x in &[min.x, max.x] {
        for &y in &[min.y, max.y] {
            for &z in &[min.z, max.z] {
                pts.push([x, y, z]);
            }
        }
    }
    pts
}

/// A dry, open ground point near the origin where a horse fits with no solids around.
fn open_spot(wgen: &WorldGenerator) -> Vec3 {
    let physics = PhysicsWorld::new();
    let ground = |x: f32, z: f32| wgen.height(x, z);
    let g = HorseGround { wgen, physics: &physics, ground: &ground };
    (0..40)
        .flat_map(|i| (0..40).map(move |j| Vec3::new(-300.0 + i as f32 * 15.0, 0.0, -300.0 + j as f32 * 15.0)))
        .find(|&p| purchase_spot(g.wgen, g.physics, g.ground, p).is_some())
        .expect("the world has an open spot for a horse")
}

#[test]
fn ride_fix_e_feed_saddle_mount_in_order() {
    // The real E press (`tamed_e`), three times with food and a saddle in the bag, then the mount
    let mut sim = sim_with_horse(0.0, false);
    sim.tamed.as_mut().expect("a tamed horse").position = Vec3::new(0.5, 0.0, 0.0);
    sim.care.saddled = false;
    sim.care.fed = 70.0;
    let mut bag = Inventory::default();
    bag.add("apple", 1);
    bag.add(SADDLE_ITEM, 1);
    let range = sim.config.feed_range_m;
    let dist = 0.5;

    // Press 1: an apple in reach, the horse not full: feed
    let (action, toast) = tamed_e(&mut sim, &mut bag, dist, range, true);
    assert_eq!(action, TamedAction::Feed);
    assert!(toast.is_some_and(|t| t.contains("eats")), "the feed toast says what it ate");
    assert!(!bag.has("apple", 1), "the apple is gone");
    assert!((sim.care.fed - 95.0).abs() < 1e-3, "fed rose by 25 to 95");

    // Press 2: no food left: saddle. The saddle leaves the bag now, but the horse is not saddled yet
    let (action, _) = tamed_e(&mut sim, &mut bag, dist, range, true);
    assert_eq!(action, TamedAction::Saddle);
    assert!(!bag.has(SADDLE_ITEM, 1), "the saddle leaves the bag at once");
    assert!(!sim.care.saddled, "saddling takes the pause first");
    assert!(sim.saddling.is_some(), "the saddling pause runs");

    // Press 3 during the pause: nothing happens, and in particular no mount and no follow/stay flip
    let mode_before = sim.tamed.as_ref().map(|t| t.mode);
    let (action, _) = tamed_e(&mut sim, &mut bag, dist, range, true);
    assert_eq!(action, TamedAction::Saddling);
    assert!(!matches!(sim.ride_phase, RidePhase::Mounting(_)), "a press during the pause does NOT mount");
    assert_eq!(sim.tamed.as_ref().map(|t| t.mode), mode_before, "a press during the pause does not toggle follow/stay");
    sim.tick_care(0.5, false);
    assert!(!sim.care.saddled, "half the pause is not enough");
    sim.tick_care(0.6, false);
    assert!(sim.care.saddled, "after saddleSeconds (1.0 s) the horse is saddled");
    assert!(sim.saddling.is_none());

    // Press 4: saddled and in reach: mount
    let (action, toast) = tamed_e(&mut sim, &mut bag, dist, range, true);
    assert_eq!(action, TamedAction::Mount);
    assert!(toast.is_none(), "a mount that works shows no toast");
    assert!(matches!(sim.ride_phase, RidePhase::Mounting(_)), "E starts the mount");
}

#[test]
fn ride_fix_e_without_a_press_only_names_the_action() {
    let mut sim = sim_with_horse(0.0, false);
    let mut bag = Inventory::default();
    bag.add(SADDLE_ITEM, 1);
    let range = sim.config.feed_range_m;
    let (action, toast) = tamed_e(&mut sim, &mut bag, 0.5, range, false);
    assert_eq!(action, TamedAction::Saddle, "the prompt says saddle");
    assert!(toast.is_none());
    assert!(bag.has(SADDLE_ITEM, 1), "no press, nothing taken");
    assert!(!sim.care.saddled && sim.saddling.is_none());
    assert_eq!(tamed_prompt_for(action, &sim), "[E] Saddle the horse");
}

#[test]
fn ride_fix_a_mount_refused_before_the_saddle_is_on() {
    let mut sim = sim_with_horse(0.0, false);
    sim.care.saddled = false;
    let mut bag = Inventory::default();
    let range = sim.config.feed_range_m;
    let (action, toast) = tamed_e(&mut sim, &mut bag, 0.5, range, true);
    assert_eq!(action, TamedAction::Toggle, "no saddle and none in the bag: follow/stay, not a mount");
    assert!(toast.is_some());
    assert!(matches!(sim.ride_phase, RidePhase::Off));
}

#[test]
fn ride_fix_purchase_spot_moves_off_a_wall_and_refuses_when_boxed_in() {
    let wgen = world();
    let cand = open_spot(&wgen);
    let g0 = wgen.height(cand.x, cand.z);
    let ground = |x: f32, z: f32| wgen.height(x, z);
    // One wall 1 m in front of the spot (on the +Z side, 20 m long): the spot moves to the far side
    let mut one = PhysicsWorld::new();
    one.add_static(&[box_points(Vec3::new(cand.x - 10.0, g0 - 1.0, cand.z + 0.95), Vec3::new(cand.x + 10.0, g0 + 2.0, cand.z + 1.05))], Vec3::ZERO, 0.0, 1.0);
    one.update_broad_phase();
    let moved = purchase_spot(&wgen, &one, &ground, cand).expect("a free spot behind the wall");
    assert!(moved.z < cand.z - 1.5, "the horse lands behind the wall's reach: z {} vs {}", moved.z, cand.z);

    // Walls on both sides (1 m away): every candidate offset has a wall in its reach, so no spot
    let mut two = PhysicsWorld::new();
    two.add_static(&[box_points(Vec3::new(cand.x - 10.0, g0 - 1.0, cand.z + 0.95), Vec3::new(cand.x + 10.0, g0 + 2.0, cand.z + 1.05))], Vec3::ZERO, 0.0, 1.0);
    two.add_static(&[box_points(Vec3::new(cand.x - 10.0, g0 - 1.0, cand.z - 1.05), Vec3::new(cand.x + 10.0, g0 + 2.0, cand.z - 0.95))], Vec3::ZERO, 0.0, 1.0);
    two.update_broad_phase();
    assert!(purchase_spot(&wgen, &two, &ground, cand).is_none(), "boxed in: no spot");

    // The purchase is refused: no horse, and the money stays
    let g = HorseGround { wgen: &wgen, physics: &two, ground: &ground };
    let mut sim = sim_with_horse(0.0, false);
    sim.tamed = None;
    let mut wallet = Wallet::new(300);
    let err = buy_dealer_horse(&mut sim, &mut wallet, cand, 0.0, 1, &g).unwrap_err();
    assert!(err.contains("No room for a horse"), "{err}");
    assert!(sim.tamed.is_none(), "no horse appeared inside the wall");
    assert_eq!(wallet.dollars(), 300, "a refused purchase takes no money");
}

#[test]
fn ride_fix_hungry_horse_refuses_a_gallop_and_sets_the_note() {
    let wgen = world();
    let physics = PhysicsWorld::new();
    let ground = |_: f32, _: f32| 0.0;
    let w = RideWorld { wgen: &wgen, physics: &physics, ground: &ground };
    let mut sim = sim_with_horse(0.0, true);
    sim.care.fed = 10.0;
    let mut riding = game::Riding::Horse(sim.tamed.as_ref().expect("a horse").id.to_string());
    let mut player = Player::new(Vec3::ZERO);
    let gallop = controls_for(Gait::Gallop);
    let ev = frame_ride(1.0 / 60.0, gallop, &w, &mut sim, &mut riding, &mut player);
    assert_eq!(ev, RideEvent::None);
    assert_eq!(sim.ride.gait, Gait::Trot, "a hungry horse trots instead of galloping");
    assert!(sim.hungry_gallop_refused, "the refused gallop leaves the note for the toast");
    assert!(!sim.hungry_toasted, "the toast is for the app to show once");

    // Fed up again: no note, and the next hungry spell may toast again
    sim.care.fed = 80.0;
    sim.hungry_toasted = true;
    sim.hungry_gallop_refused = false;
    frame_ride(1.0 / 60.0, gallop, &w, &mut sim, &mut riding, &mut player);
    assert_eq!(sim.ride.gait, Gait::Gallop, "a fed horse gallops");
    assert!(!sim.hungry_gallop_refused);
    assert!(!sim.hungry_toasted, "the toast can show again in the next hungry spell");
}

#[test]
fn ride_fix_mount_picture_holds_half_way_up() {
    let wgen = world();
    let physics = PhysicsWorld::new();
    let ground = |_: f32, _: f32| 0.0;
    let w = RideWorld { wgen: &wgen, physics: &physics, ground: &ground };
    let mut sim = sim_with_horse(0.0, true);
    let mut riding = game::Riding::None;
    let mut player = Player::new(Vec3::ZERO);
    let mount = sim.ride_cfg.mount_seconds;
    sim.ride_picture = Some(super::picture::RidePicture { gait: Gait::Idle, cam: super::picture::CamSide::Side, mid_mount: true, solid: false });
    sim.ride_phase = RidePhase::Mounting(mount * 0.5);
    for _ in 0..600 {
        frame_ride(1.0 / 60.0, controls_for(Gait::Idle), &w, &mut sim, &mut riding, &mut player);
    }
    assert!(matches!(sim.ride_phase, RidePhase::Mounting(_)), "the mount picture stays mid-mount");
    assert!(riding.horse_id().is_none(), "the rider is not on the horse yet");

    // Without the picture the same mount finishes
    sim.ride_picture = None;
    let ev = frame_ride(mount, controls_for(Gait::Idle), &w, &mut sim, &mut riding, &mut player);
    assert_eq!(ev, RideEvent::Mounted, "a real mount finishes after mountSeconds");
}

#[test]
fn ride_fix_solid_scene_puts_a_fence_across_the_path_and_a_tree_beside_it() {
    // The horse faces -Z (yaw 0): the fence is at z -7, one section either side of x 0; the tree at (2, -12)
    let horse = Vec3::new(0.0, 0.0, 0.0);
    let items = solid_scenery(horse, 0.0, &|_, _| 0.0);
    let fences: Vec<&Vec3> = items.iter().filter(|(m, _, _)| *m == "fence_wood_section").map(|(_, p, _)| p).collect();
    assert_eq!(fences.len(), 2, "two fence sections make the line");
    for f in &fences {
        assert!((f.z + 7.0).abs() < 1e-4, "the fence is 7 m ahead: z {}", f.z);
    }
    assert!((fences[0].x + fences[1].x).abs() < 1e-4 && fences[0].x < 0.0, "the sections sit either side of the path");
    let tree = items.iter().find(|(m, _, _)| *m == "tree_pine_01").expect("a tree").1;
    assert!((tree.x - 2.0).abs() < 1e-4 && (tree.z + 12.0).abs() < 1e-4, "the tree is 12 m ahead and 2 m to the right: {tree:?}");
}

#[test]
fn ride_fix_dealer_prop_goes_to_the_dealers_right_and_front() {
    let dealer = HorseDealerPlace { position: Vec3::new(10.0, 1.0, 10.0), yaw: 0.0 };
    let prop = DealerProp { model: "woodpile".into(), right: 2.0, forward: 1.0, yaw: 0.25 };
    let (at, yaw) = dealer_prop_place(&dealer, &prop);
    assert!((at - Vec3::new(12.0, 1.0, 9.0)).length() < 1e-4, "right is +X at yaw 0, forward is -Z: {at:?}");
    assert!((yaw - 0.25).abs() < 1e-6);
}

#[test]
fn ride_fix_dealer_props_and_figure_are_solid_in_the_pack() {
    // Every dealer prop and the dealer's figure have colliders in models.pack (so they stop a horse and a player)
    let pack = pack::ModelPack::load(paths::repo_path("assets/models.pack")).expect("load models.pack");
    let props = dealer_props();
    assert!(!props.is_empty(), "data/horse_care.json lists the dealer's props");
    for prop in props {
        let model = pack.find(&prop.model).unwrap_or_else(|| panic!("{} is in models.pack", prop.model));
        assert!(!model.colliders.is_empty(), "{} has colliders", prop.model);
    }
    // The dealer figure is solid either way: the model's colliders, or the person-sized box
    let figure = pack.find("npc_mechanic").or_else(|| pack.find("npc_trader"));
    assert!(!dealer_figure_shapes(figure).is_empty(), "the dealer figure has a collider");
}
