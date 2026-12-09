//! Unit tests for faction standings, tiers, trader standing and saving.

use serde_json::json;

use super::*;

const TEST_JSON: &str = r##"{
  "repMin": -100,
  "repMax": 100,
  "refuseAtOrBelow": -50,
  "tiers": [
    { "minRep": 50, "name": "Honored", "priceMult": 0.8 },
    { "minRep": 20, "name": "Friendly", "priceMult": 0.9 },
    { "minRep": -19, "name": "Neutral", "priceMult": 1.0 },
    { "minRep": -49, "name": "Unfriendly", "priceMult": 1.1 },
    { "minRep": -100, "name": "Hostile", "priceMult": 1.2 }
  ],
  "factions": [
    { "id": "railroad_guild", "name": "Railroad Guild", "color": "#d9a441", "startRep": 0 },
    { "id": "free_traders", "name": "Free Traders", "color": "#5aa9d6", "startRep": 0 },
    { "id": "iron_remnant", "name": "Iron Remnant", "color": "#b45a5a", "startRep": 0 },
    { "id": "scrap_raiders", "name": "Scrap Raiders", "color": "#8a8a6a", "startRep": -20 }
  ],
  "traders": {
    "camp_trader": "free_traders",
    "rooftop_trader": "railroad_guild",
    "gunsmith": "iron_remnant"
  },
  "towns": { "halden": "free_traders", "dusthollow": "free_traders", "frostmere": "iron_remnant" },
  "guildFaction": "railroad_guild",
  "guildJobRep": 5,
  "sellRep": 1,
  "npcKillRep": 10,
  "defaultFaction": "free_traders"
}"##;

fn config() -> FactionsConfig {
    FactionsConfig::from_json(TEST_JSON).expect("test factions config loads")
}

#[test]
fn config_has_the_four_factions_and_tiers() {
    let cfg = config();
    assert_eq!(cfg.factions.len(), 4);
    assert_eq!(cfg.faction("railroad_guild").unwrap().name, "Railroad Guild");
    assert_eq!(cfg.faction("free_traders").unwrap().name, "Free Traders");
    assert_eq!(cfg.faction("iron_remnant").unwrap().name, "Iron Remnant");
    assert_eq!(cfg.faction("scrap_raiders").unwrap().name, "Scrap Raiders");
    assert_eq!(cfg.tier_for(0).unwrap().name, "Neutral");
}

#[test]
fn bad_config_is_rejected() {
    let broken = TEST_JSON.replace("\"refuseAtOrBelow\": -50", "\"refuseAtOrBelow\": 500");
    assert!(FactionsConfig::from_json(&broken).is_err());
    let unknown = TEST_JSON.replace("\"camp_trader\": \"free_traders\"", "\"camp_trader\": \"nobody\"");
    assert!(FactionsConfig::from_json(&unknown).is_err());
}

#[test]
fn new_state_starts_at_each_factions_start_rep() {
    let cfg = config();
    let state = FactionState::new(&cfg);
    assert_eq!(state.rep("railroad_guild"), 0);
    assert_eq!(state.rep("scrap_raiders"), -20);
    assert_eq!(state.rep("unknown_faction"), 0);
}

#[test]
fn rep_is_clamped_to_the_config_range() {
    let cfg = config();
    let mut state = FactionState::new(&cfg);
    assert_eq!(state.add_rep("free_traders", 500, &cfg), 100);
    assert_eq!(state.add_rep("free_traders", -1000, &cfg), -100);
    state.set_rep("free_traders", 250, &cfg);
    assert_eq!(state.rep("free_traders"), 100);
}

#[test]
fn unknown_factions_are_not_created() {
    let cfg = config();
    let mut state = FactionState::new(&cfg);
    assert_eq!(state.add_rep("nobody", 5, &cfg), 0);
    assert_eq!(state.entries().count(), cfg.factions.len());
}

#[test]
fn tiers_set_price_and_refuse_at_the_floor() {
    let cfg = config();
    let mut state = FactionState::new(&cfg);

    state.set_rep("free_traders", 60, &cfg);
    assert_eq!(state.tier_name("free_traders", &cfg), "Honored");
    assert!((state.price_multiplier("free_traders", &cfg) - 0.8).abs() < 1e-6);
    assert!(!state.refuses("free_traders", &cfg));

    state.set_rep("free_traders", 25, &cfg);
    assert_eq!(state.tier_name("free_traders", &cfg), "Friendly");
    assert!((state.price_multiplier("free_traders", &cfg) - 0.9).abs() < 1e-6);

    state.set_rep("free_traders", -20, &cfg);
    assert_eq!(state.tier_name("free_traders", &cfg), "Unfriendly");
    assert!((state.price_multiplier("free_traders", &cfg) - 1.1).abs() < 1e-6);

    // At the floor trade is refused; one above it is not.
    state.set_rep("free_traders", -50, &cfg);
    assert!(state.refuses("free_traders", &cfg));
    state.set_rep("free_traders", -49, &cfg);
    assert!(!state.refuses("free_traders", &cfg));
}

#[test]
fn trader_standing_uses_the_data_mapping() {
    let cfg = config();
    let mut state = FactionState::new(&cfg);
    state.set_rep("railroad_guild", 30, &cfg);
    state.set_rep("free_traders", 30, &cfg);

    let camp = state.standing_for_trader("camp_trader", &cfg);
    assert_eq!(camp.faction_id, "free_traders");
    assert_eq!(camp.tier, "Friendly");

    let roof = state.standing_for_trader("rooftop_trader", &cfg);
    assert_eq!(roof.faction_id, "railroad_guild");
    assert_eq!(roof.rep, 30);
    assert!((roof.price_mult - 0.9).abs() < 1e-6);

    // A trader with no line falls back to defaultFaction.
    let other = state.standing_for_trader("unknown_shop", &cfg);
    assert_eq!(other.faction_id, "free_traders");
}

#[test]
fn town_mapping_uses_the_data_and_falls_back() {
    let cfg = config();
    assert_eq!(cfg.faction_for_town("halden"), "free_traders");
    assert_eq!(cfg.faction_for_town("frostmere"), "iron_remnant");
    assert_eq!(cfg.faction_for_town("unknown_town"), "free_traders");
}

#[test]
fn guild_job_kill_and_sale_change_rep() {
    let cfg = config();
    let mut state = FactionState::new(&cfg);

    assert_eq!(state.on_guild_job(&cfg), 5);
    assert_eq!(state.rep("railroad_guild"), 5);

    assert_eq!(state.on_npc_killed("iron_remnant", &cfg), -10);
    assert_eq!(state.rep("iron_remnant"), -10);

    assert_eq!(state.on_sold_to_trader("camp_trader", &cfg), 1);
    assert_eq!(state.rep("free_traders"), 1);
}

#[test]
fn save_round_trip_keeps_reps() {
    let cfg = config();
    let mut state = FactionState::new(&cfg);
    state.set_rep("railroad_guild", 42, &cfg);
    state.set_rep("scrap_raiders", -100, &cfg);

    let saved = state.to_save();
    assert_eq!(saved["rep"]["railroad_guild"], json!(42));

    let mut loaded = FactionState::default();
    loaded.from_save(&saved, &cfg).expect("save loads");
    assert_eq!(loaded, state);
}

#[test]
fn old_or_damaged_saves_still_load() {
    let cfg = config();
    // No factions key at all: the caller keeps a fresh state (from_save is only called with a value).
    let mut state = FactionState::new(&cfg);

    // An old save with one faction: the missing ones come back at their start reps.
    let old = json!({ "rep": { "free_traders": 12 } });
    state.from_save(&old, &cfg).expect("old save loads");
    assert_eq!(state.rep("free_traders"), 12);
    assert_eq!(state.rep("scrap_raiders"), -20);

    // A damaged value resets to the start and reports the error.
    let err = state.from_save(&json!("not a faction save"), &cfg);
    assert!(err.is_err());
    assert_eq!(state, FactionState::new(&cfg));
}
