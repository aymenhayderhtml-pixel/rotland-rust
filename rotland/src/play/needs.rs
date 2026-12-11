//! Hunger and thirst over time, medical upkeep, meal buffs and food spoilage,
//! and the reset after a respawn.

use super::PlayState;

impl PlayState {
    /// Hunger and thirst drain, medical conditions tick, meal buffs count down and food in the
    /// bag spoils by `game_hours`; returns (damage, healing from being well fed).
    #[allow(clippy::too_many_arguments)]
    pub fn needs_tick(&mut self, dt: f32, game_hours: f32, sprinting: bool, dead: bool, health: (f32, f32), stamina: &mut game::Stamina) -> (f32, f32) {
        if health.1 > 0.0 {
            self.player_health = (health.0 / health.1).clamp(0.0, 1.0);
        }
        self.use_cooldown = (self.use_cooldown - dt).max(0.0);
        // V10 S3: meal buffs run on real time, food in the bag spoils on game time.
        self.nutrition.tick(dt);
        game::nutrition::tick_inventory(&mut self.inventory, &self.items, game_hours);
        let damage = self.hunger.update(dt, sprinting, dead) + self.thirst.update(dt, sprinting, dead);
        let heal = game::WellFedRegen::update(&self.hunger, &self.thirst, health.0, health.1, dead, &self.survival.well_fed, dt);
        game::update_stamina_regen_multiplier(stamina, &self.hunger, &self.thirst, self.survival.stamina.low_needs_regen_multiplier);
        stamina.regen_multiplier *= self.nutrition.stamina_multiplier();
        stamina.regen_multiplier *= crate::profession_play::mods(self).stamina_mul();
        // V10 W8 S7: fatigue slows stamina regen; at 100 the player passes out (clock skip in world_prompts)
        stamina.regen_multiplier *= self.fatigue.regen_multiplier();
        if !dead && self.fatigue.state.tick(&self.fatigue.cfg, dt, game_hours, sprinting) {
            self.show_toast("You pass out from exhaustion".into());
        }
        let medical_damage = self.medical_tick(if dead { 0.0 } else { dt });
        (damage + medical_damage, heal)
    }

    /// Bleeding damage, infection growth and vomiting; returns health to remove this frame.
    fn medical_tick(&mut self, dt: f32) -> f32 {
        let cfg = self.medical_cfg.clone();
        let tick = self.medical.update(dt, &cfg);
        if let Some((hunger, thirst)) = tick.vomit {
            self.hunger.restore(-hunger);
            self.thirst.restore(-thirst);
            self.show_toast("You vomit".into());
        }
        tick.hp_drain
    }

    /// After a respawn the needs start at Godot's respawn value, the conditions are gone and
    /// the meal buffs are lost.
    pub fn needs_respawn(&mut self) {
        let v = self.survival.respawn_needs_value;
        self.hunger.set(v);
        self.thirst.set(v);
        self.medical.clear();
        self.nutrition.clear();
    }
}
