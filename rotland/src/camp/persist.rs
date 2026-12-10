//! Camp save and load: writes each camp system under its save id and reads it back.

use super::*;

impl Camp {
    /// Writes every camp system under its Godot save id.
    pub fn save_into(&self, sys: &mut save::Systems) {
        sys.wallet = Some(save::WalletSaveData { dollars: self.wallet.dollars() });
        if let Ok(d) = serde_json::from_value(self.difficulty.to_save()) {
            sys.difficulty = Some(d);
        }
        sys.extra.insert(game::BANK_SAVE_ID.into(), self.bank.to_save());
        sys.extra.insert("farm".into(), self.farm.to_save());
        // NOTE(R10-09): ws.campfires is now captured in session::capture (SAVE-001 / ARCH-002)
        sys.extra.insert(game::TRADER_SAVE_ID.into(), self.trader.to_save());
        sys.extra.insert(game::GUNSMITH_SAVE_ID.into(), self.gunsmith.to_save());
        if self.upgrades.gunsmith_level > 0 {
            sys.extra.insert("gunsmith_level".into(), serde_json::json!(self.upgrades.gunsmith_level));
        }
        sys.extra.insert("skills".into(), self.skills.to_save());
        // V10 P2: the profession, traits and sandbox the world started with
        sys.extra
            .insert(game::professions::SAVE_ID.into(), self.profession.to_save());
        sys.extra.insert("bounties".into(), self.bounties.to_save());
        sys.extra.insert("distress".into(), self.distress.to_save());
        sys.extra.insert(game::factions::FACTIONS_SAVE_ID.into(), self.factions.to_save());
        if let Ok(v) = serde_json::to_value(self.guild.to_state()) {
            sys.extra.insert("guild".into(), v);
        }
        sys.extra.insert("camp_nights".into(), self.nights.to_save());
        sys.extra.insert(game::LIVING_WORLD_SAVE_ID.into(), self.living.to_save());
        // V10-W3 B5: workstation queues attach to their build part ids on load
        sys.extra.insert("workstations".into(), self.workstations.to_save());
        let mut visited: Vec<String> = self.settlements.visited().iter().cloned().collect();
        visited.sort();
        sys.settlements = Some(save::SettlementsSaveData {
            visited,
            respawn: self.settlements.respawn_id().map(|s| s.to_string()),
            camp_upgrades: self.upgrades_to_save(),
        });
    }

    /// Reads back whatever a save has (Godot saves have all of them).
    /// Returns warning messages for any damaged data that was reset (SAVE-004).
    pub fn load_from(&mut self, sys: &save::Systems) -> Vec<String> {
        let mut warnings = Vec::new();
        if let Some(w) = &sys.wallet {
            self.wallet.set(w.dollars);
        }
        if let Some(d) = &sys.difficulty
            && let Ok(v) = serde_json::to_value(d)
        {
            self.difficulty = DifficultySettings::from_save(&v, &self.difficulty_config);
        }
        if let Some(ws) = &sys.worldstate
            && let Ok(v) = serde_json::to_value(&ws.campfires)
            && let Err(e) = self.campfires.from_save(&v)
        {
            log::warn!("campfires not loaded: {e}");
            warnings.push("Campfire data was damaged and was reset".to_string());
        }
        if let Some(v) = sys.extra.get("farm")
            && let Err(e) = self.farm.from_save(v)
        {
            log::warn!("farm not loaded: {e}");
            warnings.push("Farm data was damaged and was reset".to_string());
        }
        if let Some(v) = sys.extra.get(game::BANK_SAVE_ID) {
            self.bank.from_save(v);
        }
        if let Some(v) = sys.extra.get(game::TRADER_SAVE_ID) {
            self.trader.from_save(v);
        }
        if let Some(v) = sys.extra.get(game::GUNSMITH_SAVE_ID) {
            self.gunsmith.from_save(v);
        }
        if let Some(lvl) = sys.extra.get("gunsmith_level").and_then(|v| v.as_u64()) {
            self.upgrades.gunsmith_level = lvl.min(u8::MAX as u64) as u8;
        }
        if let Some(v) = sys.extra.get("skills") {
            self.skills.from_save(v);
        }
        // V10 P2: the saved profession choice (old saves have no key)
        if let Some(v) = sys.extra.get(game::professions::SAVE_ID) {
            self.profession.from_save(v);
        }
        if let Some(v) = sys.extra.get("bounties")
            && let Err(e) = self.bounties.from_save(v)
        {
            log::warn!("bounties not loaded: {e:?}");
            warnings.push("Bounty data was damaged and was reset".to_string());
        }
        if let Some(v) = sys.extra.get("distress")
            && let Err(e) = self.distress.from_save(v)
        {
            log::warn!("distress not loaded: {e}");
            warnings.push("Radio call data was damaged and was reset".to_string());
        }
        if let Some(v) = sys.extra.get(game::factions::FACTIONS_SAVE_ID)
            && let Err(e) = self.factions.from_save(v, &self.factions_config)
        {
            log::warn!("factions not loaded: {e}");
            warnings.push("Faction data was damaged and was reset".to_string());
        }
        if let Some(v) = sys.extra.get("guild") {
            match serde_json::from_value(v.clone()) {
                Ok(st) => self.guild.apply_state(st),
                Err(e) => log::warn!("guild not loaded: {e}"),
            }
        }
        // R95: no key (an old save) keeps the fresh living world
        if let Some(v) = sys.extra.get(game::LIVING_WORLD_SAVE_ID) {
            self.living = game::LivingWorld::from_save_value(v, &self.living_cfg, &self.threat_cfg);
        }
        if let Some(v) = sys.extra.get("camp_nights")
            && !self.nights.load_save(v)
        {
            log::warn!("camp_nights not loaded: damaged data");
            warnings.push("Camp night data was damaged and was reset".to_string());
        }
        // V10-W3 B5: saved workstation queues (they attach to their parts on the next sync)
        if let Some(v) = sys.extra.get("workstations") {
            self.workstations.from_save(v);
        }
        if let Some(st) = &sys.settlements {
            self.load_upgrades_from_save(&st.camp_upgrades);
            if let Ok(v) = serde_json::to_value(st) {
                self.settlements.from_save(&v);
            }
        } else if let Some(v) = sys.extra.get("settlements") {
            self.settlements.from_save(v);
        }
        if let Some(levels) = camp_upgrade_view::override_levels() {
            self.upgrades.walls_level = levels.walls;
            self.upgrades.guards_level = levels.guards;
            self.upgrades.workshop_level = levels.workshop;
            self.upgrades.traders_level = levels.traders;
            self.upgrades.gunsmith_level = levels.gunsmith;
            fill_override_walls(&mut self.upgrades, &self.upgrades_config);
        }
        warnings
    }
}
