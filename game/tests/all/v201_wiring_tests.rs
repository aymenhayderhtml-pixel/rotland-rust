use std::sync::Arc;

use game::economy::{sell_price, sell_price_now, sell_to_trader, EconomyConfigData, TraderStock, Wallet};
use game::farming::{FarmConfig, FarmManager};
use game::guns_fire::{resolve_hits, GunTarget, Ray};
use game::items::{Inventory, ItemRegistry};
use game::melee::{Attacker, MeleeSwing, MeleeTarget};
use game::skills::{combat_xp_for_kill, AgilityTracker, SkillRegistry, SkillSystem, HEADSHOT_MULTIPLIER, METRES_PER_AGILITY_XP};
use game::survival::{apply_item_effects, NeedStat, SurvivalData};
use game::zombie::ZombieDefs;
use game::{Actions, Player, Stamina, WeaponRegistry, WALK_SPEED};
use glam::{IVec2, Vec2, Vec3};
use physics::{CharacterMover, PhysicsWorld, CHUNK_SAMPLES};

fn flat_world() -> PhysicsWorld {
    let mut world = PhysicsWorld::new();
    let heights = vec![0.0f32; CHUNK_SAMPLES * CHUNK_SAMPLES];
    world.add_ground_chunk(IVec2::new(0, 0), &heights);
    world
}

fn skills_at_zero_bonus() -> SkillSystem {
    let reg = Arc::new(SkillRegistry::from_repo().expect("data/skills.json"));
    SkillSystem::new(reg)
}

#[test]
fn selling_lowers_price_and_closed_trader_refuses() {
    let items = ItemRegistry::from_repo().expect("data/items.json");
    let reg = Arc::new(items.clone());
    let cfg = EconomyConfigData::from_repo().expect("data/economy.json");
    let def = items.get("canned_beans").expect("canned_beans");

    let mut stock = TraderStock::new(&cfg);
    stock.set_supply_demand(&cfg.supply_demand);
    let initial_price = sell_price_now(&stock, def, cfg.sell_rate);
    assert_eq!(initial_price, sell_price(def, cfg.sell_rate));

    let mut wallet = Wallet::new(0);
    let mut bag = Inventory::with_capacity_and_registry(24, 40.0, reg);
    bag.add_with_registry("canned_beans", 5, &items);

    let sold = sell_to_trader(&mut wallet, &mut bag, &mut stock, "canned_beans", 3, cfg.sell_rate, &items);
    assert_eq!(sold, 3);
    assert_eq!(wallet.dollars(), 3 * initial_price);
    let after_price = sell_price_now(&stock, def, cfg.sell_rate);
    assert!(after_price < initial_price, "expected {after_price} < {initial_price}");

    // Closed (overrun) trader refuses selling and shows 0 price
    stock.set_closed(true);
    assert_eq!(sell_price_now(&stock, def, cfg.sell_rate), 0);
    let closed_sold = sell_to_trader(&mut wallet, &mut bag, &mut stock, "canned_beans", 2, cfg.sell_rate, &items);
    assert_eq!(closed_sold, 0);
    assert_eq!(bag.count("canned_beans"), 2);
}

#[test]
fn combat_melee_bonus_applies_above_base_and_unchanged_at_base() {
    let weapons = WeaponRegistry::load(&paths::repo_path("data/weapons.json")).expect("weapons.json");
    let bat = weapons.get("bat").expect("bat").clone();
    let physics = flat_world();
    let attacker = Attacker {
        id: 1,
        position: Vec3::new(10.0, 0.0, 10.0),
        facing: Vec3::NEG_Z,
        eye: Vec3::new(10.0, 1.7, 10.0),
    };
    let targets = [MeleeTarget {
        id: 7,
        position: Vec3::new(10.0, 0.0, 8.8),
        radius: 0.4,
    }];

    let swing_dmg = |skills: &SkillSystem| {
        let mut w = bat.clone();
        w.damage *= 1.0 + skills.get_bonus("meleeDamage");
        let mut swing = MeleeSwing::new();
        let mut stamina = Stamina::default();
        assert!(swing.try_start(&w, &mut stamina));
        let hits = swing.update(w.windup + 0.01, attacker, &targets, &physics);
        assert_eq!(hits.len(), 1);
        hits[0].damage.amount
    };

    let mut skills = skills_at_zero_bonus();
    assert_eq!(skills.get_bonus("meleeDamage"), 0.0);
    let base_dmg = swing_dmg(&skills);
    assert!((base_dmg - bat.damage).abs() < 1e-4);

    skills.add_xp("combat", 500.0);
    assert!(skills.get_bonus("meleeDamage") > 0.0);
    let boosted_dmg = swing_dmg(&skills);
    assert!(boosted_dmg > base_dmg, "expected {boosted_dmg} > {base_dmg}");
}

#[test]
fn combat_gun_bonus_applies_above_base_and_unchanged_at_base() {
    let weapons = WeaponRegistry::load(&paths::repo_path("data/weapons.json")).expect("weapons.json");
    let pistol = weapons.get("pistol").expect("pistol").clone();
    let physics = flat_world();
    let rays = [Ray {
        origin: Vec3::new(10.0, 1.0, 40.0),
        dir: Vec3::NEG_Z,
    }];
    let targets = [GunTarget {
        id: 5,
        position: Vec3::new(10.0, 0.0, 30.0),
        body_radius: 0.4,
        head_center: Vec3::new(10.0, 1.6, 30.0),
        head_radius: 0.2,
        headshots: true,
    }];

    let shot_dmg = |skills: &SkillSystem| {
        let mut w = pistol.clone();
        w.damage *= 1.0 + skills.get_bonus("gunDamage");
        let hits = resolve_hits(&rays, &w, &targets, &physics, w.range);
        assert_eq!(hits.len(), 1);
        hits[0].damage.as_ref().expect("target hit").amount
    };

    let mut skills = skills_at_zero_bonus();
    assert_eq!(skills.get_bonus("gunDamage"), 0.0);
    let base_dmg = shot_dmg(&skills);
    assert!((base_dmg - pistol.damage).abs() < 1e-4);

    skills.add_xp("combat", 500.0);
    assert!(skills.get_bonus("gunDamage") > 0.0);
    let boosted_dmg = shot_dmg(&skills);
    assert!(boosted_dmg > base_dmg, "expected {boosted_dmg} > {base_dmg}");
}

#[test]
fn agility_stamina_max_and_move_speed_bonuses() {
    let physics = flat_world();
    let mover = CharacterMover::default();
    let mut skills = skills_at_zero_bonus();
    assert_eq!(skills.get_bonus("staminaMax"), 0.0);
    assert_eq!(skills.get_bonus("moveSpeed"), 0.0);

    let max_at_base = Stamina::default().max * (1.0 + skills.get_bonus("staminaMax"));
    assert_eq!(max_at_base, Stamina::default().max);

    let run_walk_speed = |bonus: f32| {
        let mut p = Player::new(Vec3::new(10.0, 0.0, 10.0));
        p.speed_multiplier *= 1.0 + bonus;
        let actions = Actions {
            move_vec: Vec2::new(0.0, -1.0),
            ..Default::default()
        };
        for _ in 0..60 {
            p.update(&actions, 0.0, &physics, &mover, 1.0 / 60.0);
        }
        p.horizontal_speed()
    };

    let base_speed = run_walk_speed(skills.get_bonus("moveSpeed"));
    assert!((base_speed - WALK_SPEED).abs() < 0.05);

    skills.add_xp("agility", 1000.0);
    assert!(skills.get_bonus("staminaMax") > 0.0);
    assert!(skills.get_bonus("moveSpeed") > 0.0);

    let mut boosted_stamina = Stamina {
        current: 99.0,
        max: Stamina::default().max * (1.0 + skills.get_bonus("staminaMax")),
        ..Stamina::default()
    };
    boosted_stamina.update(1.0);
    assert!(boosted_stamina.max > max_at_base);
    assert!(boosted_stamina.current > max_at_base);

    let boosted_speed = run_walk_speed(skills.get_bonus("moveSpeed"));
    assert!(boosted_speed > base_speed + 0.05, "expected {boosted_speed} > {base_speed}");
}

#[test]
fn cooking_food_value_bonus_scales_cooked_food() {
    let survival = SurvivalData::from_repo().expect("data/survival.json");
    let items = ItemRegistry::from_repo().expect("data/items.json");
    let cooked_meat = items.get("cooked_meat").expect("cooked_meat");

    let mut skills = skills_at_zero_bonus();
    assert_eq!(skills.get_bonus("foodValue"), 0.0);

    let eat = |skills: &SkillSystem| {
        let mut hunger = NeedStat::from_config("hunger", &survival).unwrap();
        let mut thirst = NeedStat::from_config("thirst", &survival).unwrap();
        hunger.set(10.0);
        apply_item_effects(
            &cooked_meat.effects,
            &mut hunger,
            &mut thirst,
            1.0 + skills.get_bonus("foodValue"),
        );
        hunger.current() - 10.0
    };

    let base_gain = eat(&skills);
    assert!((base_gain - cooked_meat.effects.hunger).abs() < 1e-4);

    skills.add_xp("cooking", 500.0);
    assert!(skills.get_bonus("foodValue") > 0.0);
    let boosted_gain = eat(&skills);
    assert!(boosted_gain > base_gain, "expected {boosted_gain} > {base_gain}");
}

#[test]
fn farming_crop_yield_bonus_scales_harvest() {
    let cfg = FarmConfig::from_repo().expect("data/farming.json");
    let wheat = cfg.try_crop("wheat").expect("wheat").clone();
    let items = Arc::new(ItemRegistry::from_repo().expect("data/items.json"));

    let mut farm = FarmManager::new(cfg);
    let id_a = farm.till(Vec3::new(0.0, 0.0, 0.0)).expect("till a");
    let id_b = farm.till(Vec3::new(5.0, 0.0, 0.0)).expect("till b");
    for id in [&id_a, &id_b] {
        let p = farm.find_mut(id).unwrap();
        p.crop = Some("wheat".into());
        p.growth = wheat.total_hours();
    }

    let mut skills = skills_at_zero_bonus();
    assert_eq!(skills.get_bonus("cropYield"), 0.0);

    let mut bag = Inventory::with_capacity_and_registry(24, 100.0, items);
    let base_harvest = farm.harvest(&id_a, &mut bag, Some(&mut skills), || 0.9).expect("harvest a");
    assert_eq!(base_harvest, wheat.yield_count);

    // Level farming to >= 6 (cropYield >= 0.20, yield_for = 5, 5 * 1.20 = 6)
    skills.add_xp("farming", 1500.0);
    assert!(skills.get_level("farming") >= 6);
    assert!(skills.get_bonus("cropYield") > 0.0);
    let boosted_harvest = farm.harvest(&id_b, &mut bag, Some(&mut skills), || 0.9).expect("harvest b");
    assert!(boosted_harvest > 5, "expected cropYield bonus to push harvest above yield_for(5), got {boosted_harvest}");
}

#[test]
fn combat_kill_and_sprint_distance_award_skill_xp() {
    let defs = ZombieDefs::load_default().expect("data/zombies.json");
    let walker_xp = defs.get("walker").expect("walker").xp;
    let mut skills = skills_at_zero_bonus();

    let body_xp = combat_xp_for_kill(walker_xp, false);
    skills.add_xp("combat", body_xp);
    assert!((skills.get_xp("combat") - walker_xp).abs() < 1e-4);

    let head_xp = combat_xp_for_kill(walker_xp, true);
    assert!((head_xp - (walker_xp * HEADSHOT_MULTIPLIER).round()).abs() < 1e-4);
    skills.add_xp("combat", head_xp);
    assert!((skills.get_xp("combat") - (walker_xp + head_xp)).abs() < 1e-4);

    let mut tracker = AgilityTracker::new();
    assert_eq!(tracker.add_sprint_distance(METRES_PER_AGILITY_XP * 0.5), 0);
    assert_eq!(skills.get_xp("agility"), 0.0);

    let earned = tracker.add_sprint_distance(METRES_PER_AGILITY_XP * 1.5);
    assert_eq!(earned, 2);
    skills.add_xp("agility", earned as f32);
    assert!((skills.get_xp("agility") - 2.0).abs() < 1e-4);
}

#[test]
fn old_saves_load_without_format_changes() {
    let cfg = EconomyConfigData::from_repo().expect("data/economy.json");
    let old_trader_save = serde_json::json!({
        "qty": { "canned_beans": 4 },
        "restockDay": 3
    });
    let stock = TraderStock::from_save_value(&old_trader_save, &cfg);
    assert_eq!(stock.qty("canned_beans"), 4);
    assert_eq!(stock.last_restock_day(), 3);

    let old_skills_save = serde_json::json!({
        "combat": { "level": 3, "xp": 12.5 },
        "agility": { "level": 2, "xp": 4.0 }
    });
    let mut skills = skills_at_zero_bonus();
    skills.from_save(&old_skills_save);
    assert_eq!(skills.get_level("combat"), 3);
    assert!((skills.get_xp("combat") - 12.5).abs() < 1e-4);
    assert_eq!(skills.get_level("agility"), 2);
    assert!((skills.get_xp("agility") - 4.0).abs() < 1e-4);
    assert_eq!(skills.get_level("farming"), 1);
}
