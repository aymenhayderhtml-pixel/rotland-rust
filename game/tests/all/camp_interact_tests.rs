//! camp interact tests.

use crate::camp_tests_common::*;

#[test]
fn chat_picks_are_stable_for_fixed_seed() {
    let mut compared = 0;
    let data = CampLifeConfig::load_default().expect("data/camp_life.json must load");
    let cfg = test_settlement_config();

    let simulate_lines = |site_id: &str| -> Vec<String> {
        let site = SettlementSite::new(site_id, Vec3::ZERO, 0.0);
        let mut camp = CampLifeDirector::new(site, data.clone(), &cfg);
        camp.manual_only = true;

        let mut spoken = Vec::new();
        let step = 0.2;
        let total_seconds = 1200.0; // 20 minutes of camp life
        let mut t = 0.0;
        let mut prev_lines = 0;

        while t < total_seconds {
            camp.tick(step, 12.0, None);
            for chat in camp.chats() {
                if chat.started && chat.lines_spoken > prev_lines {
                    prev_lines = chat.lines_spoken;
                    if let Some(talker_idx) = chat.talker
                        && let Some(text) = camp.residents()[talker_idx].bubble.text()
                    {
                        spoken.push(text.to_string());
                    }
                }
            }
            t += step;
        }
        spoken
    };

    let run1 = simulate_lines("camp_fixed_seed_42");
    let run2 = simulate_lines("camp_fixed_seed_42");
    let run_diff = simulate_lines("camp_different_seed_999");

    assert!(!run1.is_empty(), "chat must pick lines during 20 minutes");
    assert_eq!(run1.len(), run2.len());
    assert_eq!(run1, run2, "identical seed must pick identical chat lines in order");
    compared += 3;

    // Different seed produces a different sequence
    assert_ne!(run1, run_diff, "different seed must vary chat lines or timing");
    compared += 1;

    for line in &run1 {
        assert!(data.chat_lines.contains(line));
        compared += 1;
    }

    println!(
        "chat_picks_are_stable_for_fixed_seed compared {compared} items (lines_spoken={})",
        run1.len()
    );
    assert!(compared > 0);
}

#[test]
fn interact_finds_trader_in_front_and_nothing_behind() {
    let mut compared = 0;
    let data = CampLifeConfig::load_default().expect("data/camp_life.json must load");
    let cfg = test_settlement_config();
    let site = SettlementSite::new("camp_1", Vec3::new(100.0, 10.0, 200.0), 0.0);

    let camp = CampLifeDirector::new(site, data, &cfg);

    // Trader is at local (-8.2, 0.0, -7.7), world (91.8, 10.0, 192.3)
    let trader_npc: &SettlementNpc = camp
        .fixed_npcs()
        .iter()
        .find(|n| n.role == "trader")
        .expect("trader must be in camp fixed npcs");
    assert_eq!(SettlementNpc::ROOT_LIFT, 1.1);
    compared += 1;
    assert_eq!(trader_npc.id, "npc_trader");
    assert_eq!(trader_npc.role, "trader");
    assert!(trader_npc.can_interact());
    assert_eq!(trader_npc.prompt(), "[E] Talk to trader");
    compared += 4;

    let trader_pos = trader_npc.position;
    assert!((trader_pos.x - 91.8).abs() < 1e-3);
    assert!((trader_pos.z - 192.3).abs() < 1e-3);
    compared += 2;

    // Player stands 1.5m south of trader, looking north (-Z) towards trader
    let player_in_front = trader_pos + Vec3::new(0.0, 0.0, 1.5);
    let facing_trader = Vec3::new(0.0, 0.0, -1.0);

    let hit = camp.nearest_interactable(player_in_front, facing_trader);
    assert!(hit.is_some(), "must find trader when standing 1.5m in front and facing trader");
    let (id, role, prompt) = hit.unwrap();
    assert_eq!(id, "npc_trader");
    assert_eq!(role, "trader");
    assert_eq!(prompt, "[E] Talk to trader");
    compared += 4;

    // Player turns around and faces south (+Z), away from trader
    let facing_away = Vec3::new(0.0, 0.0, 1.0);
    let hit_behind = camp.nearest_interactable(player_in_front, facing_away);
    assert!(hit_behind.is_none(), "must find nothing when facing away from trader");
    compared += 1;

    // Player faces east (+X), 90 degrees away from trader (exceeds 35° cone)
    let facing_side = Vec3::new(1.0, 0.0, 0.0);
    let hit_side = camp.nearest_interactable(player_in_front, facing_side);
    assert!(hit_side.is_none(), "must find nothing outside 35 degree cone");
    compared += 1;

    // Player stands 5m away (beyond 2.5m interact range)
    let player_far = trader_pos + Vec3::new(0.0, 0.0, 5.0);
    let hit_far = camp.nearest_interactable(player_far, facing_trader);
    assert!(hit_far.is_none(), "must find nothing when beyond 2.5m range");
    compared += 1;

    println!("interact_finds_trader_in_front_and_nothing_behind compared {compared} items");
    assert!(compared > 0);
}

#[test]
fn camp_has_gunsmith_npc_and_is_interactable() {
    let data = CampLifeConfig::load_default().expect("data/camp_life.json must load");
    let cfg = SettlementConfig::load_from_file(paths::repo_path("data/settlements.json"))
        .expect("data/settlements.json must load");
    assert_eq!(cfg.npc_models.get("npc_gunsmith").map(String::as_str), Some("npc_mechanic"));

    let site = SettlementSite::new("camp_1", Vec3::new(100.0, 10.0, 200.0), 0.0);
    let camp = CampLifeDirector::new(site, data, &cfg);
    let gunsmith = camp
        .fixed_npcs()
        .iter()
        .find(|n| n.id == "npc_gunsmith")
        .expect("npc_gunsmith must be in camp fixed_npcs");
    assert_eq!(gunsmith.role, "gunsmith");
    assert_eq!(gunsmith.model_id, "npc_mechanic");
    assert!(gunsmith.can_interact());
    assert_eq!(gunsmith.prompt(), "[E] Talk to gunsmith");

    let player_near = gunsmith.position + Vec3::new(0.0, 0.0, 1.5);
    let facing_north = Vec3::new(0.0, 0.0, -1.0);
    let hit = camp
        .nearest_interactable(player_near, facing_north)
        .expect("must find npc_gunsmith within 2.5m cone");
    assert_eq!(hit.0, "npc_gunsmith");
    assert_eq!(hit.1, "gunsmith");
    assert_eq!(hit.2, "[E] Talk to gunsmith");
}
