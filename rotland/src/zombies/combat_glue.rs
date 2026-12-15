//! Combat hits, damage processing, corpse recording, and kill tracking.

use game::DamageInfo;
use glam::Vec3;

use super::types::BODY_RADIUS;
use super::Zombies;

pub(super) fn zombie_flash_level(timer: f32, duration: f32) -> f32 {
    if duration > 0.0 {
        (timer / duration).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

impl Zombies {
    /// Applies a hit from the player. Returns true if it killed the zombie.
    pub fn hit(&mut self, id: u64, mut damage: DamageInfo, knockback: Vec3) -> bool {
        let vulnerable_multiplier = self.special_cfg.as_deref().map_or(1.0, |c| c.vulnerable_multiplier);
        let Some(z) = self.list.iter_mut().find(|z| z.id == id) else {
            return false;
        };
        let headshot = damage.headshot;
        let unaware = !matches!(
            z.brain.state(),
            game::zombie::ZombieState::Chase | game::zombie::ZombieState::Attack
        );
        let feet_y = z.position.y;
        if damage.hit_point != Vec3::ZERO
            && (damage.hit_point.y - feet_y) < self.defs.behaviour.leg_hit_height
        {
            damage.leg_hit = true;
        }
        if z.special_vulnerable {
            damage.amount *= vulnerable_multiplier;
        }
        // V3 W4: an adapted zombie resists its counter (Charred fire, Armoured guns...).
        let method = crate::rot_adapt_play::kill_method(&damage.damage_type, unaware);
        if let Some(traits) = self.adapt.get(&id) {
            damage.amount *= traits.resist[method as usize];
        }
        // V10 Z4: boss armor. A hit counts as "from behind" when the shot travels the way the
        // zombie faces (forward = (-sin yaw, 0, -cos yaw)); armor-piercing ammo uses the "ap" tag.
        if let Some(armor) = self.boss_armor.get(&id) {
            let forward = Vec3::new(-z.yaw.sin(), 0.0, -z.yaw.cos());
            let flat = Vec3::new(damage.direction.x, 0.0, damage.direction.z);
            let from_back = flat.dot(forward) > 0.0;
            let ap = damage.damage_type == "ap";
            damage.amount *= game::bosses::hit_multiplier(armor, from_back, ap);
        }
        // V10 Z1: the riot's torso plate takes only a quarter of a body shot; head shots are normal.
        // V10 C3: armor piercing ignores the plate, hollow point is worse against it.
        if z.kind == "riot"
            && let Some(cfg) = self.special_cfg.as_deref()
        {
            damage.amount *= game::armor_mult_for_tag(
                &damage.damage_type,
                game::zombie::riot_hit_multiplier(&cfg.riot, headshot, damage.hit_point.y - feet_y),
            );
        }
        let result = z.health.take_damage(damage.clone());
        if let Some(special) = z.special.as_mut() {
            special.on_hit(result.died_now);
        }
        let dealt = result.dealt > 0.0;
        if dealt {
            if damage.source == Some(1) {
                z.hit_flash_timer = self.hit_flash_duration;
            }
            self.blood_events.push((z.position, result.died_now));
            let flat_knock = Vec3::new(knockback.x, 0.0, knockback.z);
            if flat_knock.length_squared() > 0.0 {
                z.last_knock = flat_knock;
            }
            z.knock += flat_knock;
            if !z.is_far {
                z.shove.kick(game::springs::shove_kick(&self.shove_cfg, knockback));
            }
            z.pending_hit = Some(damage.clone());
        }
        // R87: a wound mark, and a strong hit may take a limb (a lost head kills).
        let lethal_limb = dealt && self.gore_on_hit(id, &damage);
        let Some(z) = self.list.iter_mut().find(|z| z.id == id) else {
            return false;
        };
        let mut died_now = result.died_now;
        if lethal_limb && !z.health.is_dead() {
            z.health.kill();
            died_now = true;
        }
        if died_now {
            z.death_impulse = Some(knockback);
            self.influence.on_kill(z.position);
            self.total_kills += 1;
            self.kills.push((z.kind.clone(), headshot));
            self.adapt_kills.push((z.id, z.position, method));
            if unaware {
                self.stealth_kills += 1;
            }
            self.corpses.record(z.position, self.game_time);
        }
        died_now
    }

    /// A shove from the player: flat push and stagger, no damage. Returns false for dead or immune zombies.
    pub fn shove(&mut self, id: u64, push: Vec3, stagger_seconds: f32, immune_kinds: &[String]) -> bool {
        let Some(z) = self.list.iter_mut().find(|z| z.id == id) else {
            return false;
        };
        if z.health.is_dead() || immune_kinds.contains(&z.kind) {
            return false;
        }
        let flat = Vec3::new(push.x, 0.0, push.z);
        z.knock += flat;
        z.last_knock = flat;
        z.brain.stagger_for(stagger_seconds);
        true
    }

    /// A hit that is not the player's (camp guards): a kill does not count for the player.
    pub fn hit_unclaimed(&mut self, id: u64, damage: DamageInfo, knockback: Vec3) -> bool {
        let prev_stealth = self.stealth_kills;
        let killed = self.hit(id, damage, knockback);
        if killed {
            self.total_kills = self.total_kills.saturating_sub(1);
            self.kills.pop();
            self.adapt_kills.pop();
            self.stealth_kills = prev_stealth;
        }
        killed
    }

    /// (type, was a headshot) of each zombie the player killed since the last call.
    pub fn take_kills(&mut self) -> Vec<(String, bool)> {
        std::mem::take(&mut self.kills)
    }

    /// (id, where it died, how it was killed) of each player kill since the last call,
    /// for the Rot's adaptation rules.
    pub fn take_adapt_kills(&mut self) -> Vec<(u64, Vec3, game::adapt::KillMethod)> {
        std::mem::take(&mut self.adapt_kills)
    }

    /// Number of stealth kills (unaware zombies killed by the player) since the last call.
    pub fn take_stealth_kills(&mut self) -> u32 {
        std::mem::take(&mut self.stealth_kills)
    }

    /// Base Combat XP for killing a zombie of `kind` (`data/zombies.json` `xp`).
    pub fn xp_for_kind(&self, kind: &str) -> f32 {
        self.defs.get(kind).map_or(0.0, |d| d.xp)
    }

    /// Living zombies as melee targets.
    pub fn targets(&self) -> Vec<game::melee::MeleeTarget> {
        self.list
            .iter()
            .filter(|z| !z.health.is_dead())
            .map(|z| game::melee::MeleeTarget {
                id: z.id,
                position: z.position,
                radius: BODY_RADIUS,
            })
            .collect()
    }

    pub fn alive(&self) -> usize {
        self.list.iter().filter(|z| !z.health.is_dead()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::zombie::anim_fade::AnimFade;
    use game::zombie::{AnimClip, ZombieBrain, ZombieDefs};
    use game::Health;

    fn make_test_zombie(id: u64, pos: Vec3, defs: &ZombieDefs) -> crate::zombies::Zombie {
        let def = defs.get("walker").expect("walker def").clone();
        let brain = ZombieBrain::new(&def, &defs.behaviour, pos, id);
        crate::zombies::Zombie {
            id,
            kind: "walker".to_string(),
            look: 0,
            health: Health::new(def.max_health),
            def,
            brain,
            position: pos,
            velocity: Vec3::ZERO,
            knock: Vec3::ZERO,
            yaw: 0.0,
            on_floor: true,
            gait: "zombie_shamble".to_string(),
            anim: AnimClip::Idle,
            anim_time: 0.0,
            anim_phase: 0.0,
            fade: AnimFade::default(),
            last_knock: Vec3::ZERO,
            dead_for: 0.0,
            death_impulse: None,
            pending_hit: None,
            is_far: false,
            far_dt_acc: 0.0,
            always_step: false,
            last_out: None,
            special: None,
            special_vulnerable: false,
            special_hit_wall: false,
            special_los: false,
            special_sight_timer: 0.0,
            bloater_burst_done: false,
            idle_lock_timer: 0.0,
            herd_route: None,
            hit_flash_timer: 0.0,
            shove: Default::default(),
        }
    }

    #[test]
    fn zombie_flash_level_values() {
        assert_eq!(zombie_flash_level(0.0, 0.12), 0.0);
        assert!((zombie_flash_level(0.06, 0.12) - 0.5).abs() < 1e-6);
        assert_eq!(zombie_flash_level(0.12, 0.12), 1.0);
        assert_eq!(zombie_flash_level(0.24, 0.12), 1.0);
        assert_eq!(zombie_flash_level(-0.05, 0.12), 0.0);
        assert_eq!(zombie_flash_level(0.06, 0.0), 0.0);
    }

    #[test]
    fn zombie_flash_player_source_flashes_and_records_blood() {
        let defs = ZombieDefs::load_default().expect("data/zombies.json must load");
        let pos = Vec3::new(3.0, 0.0, 4.0);
        let mut zombies = Zombies::new_for_test(defs.clone(), 0.12);
        zombies.list.push(make_test_zombie(101, pos, &defs));

        // Non-player hit: no flash, blood event recorded.
        let non_player = DamageInfo::new(10.0);
        assert!(!zombies.hit(101, non_player, Vec3::ZERO));
        assert_eq!(zombies.list[0].hit_flash_timer, 0.0);
        assert_eq!(zombies.take_blood_events(), vec![(pos, false)]);
        assert!(zombies.take_blood_events().is_empty());

        // Player hit (source == Some(1)): triggers flash and blood event.
        let mut player_hit = DamageInfo::new(15.0);
        player_hit.source = Some(1);
        assert!(!zombies.hit(101, player_hit, Vec3::ZERO));
        assert!((zombies.list[0].hit_flash_timer - 0.12).abs() < 1e-6);
        assert_eq!(zombies.take_blood_events(), vec![(pos, false)]);

        // Zero-damage hit: no flash, no blood event.
        zombies.list[0].hit_flash_timer = 0.0;
        let mut zero_hit = DamageInfo::new(0.0);
        zero_hit.source = Some(1);
        assert!(!zombies.hit(101, zero_hit, Vec3::ZERO));
        assert_eq!(zombies.list[0].hit_flash_timer, 0.0);
        assert!(zombies.take_blood_events().is_empty());

        // Killing player hit: flashes and records died_now == true.
        let mut kill_hit = DamageInfo::new(500.0);
        kill_hit.source = Some(1);
        assert!(zombies.hit(101, kill_hit, Vec3::ZERO));
        assert!((zombies.list[0].hit_flash_timer - 0.12).abs() < 1e-6);
        assert_eq!(zombies.take_blood_events(), vec![(pos, true)]);
    }

    #[test]
    fn zombie_flash_timer_ticks_down_even_when_dying() {
        let defs = ZombieDefs::load_default().expect("data/zombies.json must load");
        let mut zombies = Zombies::new_for_test(defs.clone(), 0.12);
        let mut alive = make_test_zombie(101, Vec3::new(1.0, 0.0, 1.0), &defs);
        alive.hit_flash_timer = 0.12;
        let mut dying = make_test_zombie(102, Vec3::new(2.0, 0.0, 2.0), &defs);
        let mut kill_hit = DamageInfo::new(500.0);
        kill_hit.source = Some(1);
        dying.health.take_damage(kill_hit);
        dying.hit_flash_timer = 0.12;
        zombies.list.push(alive);
        zombies.list.push(dying);

        Zombies::tick_hit_flash(&mut zombies.list, 0.06);
        assert!((zombies.list[0].hit_flash_timer - 0.06).abs() < 1e-5);
        assert!((zombies.list[1].hit_flash_timer - 0.06).abs() < 1e-5);

        Zombies::tick_hit_flash(&mut zombies.list, 0.10);
        assert_eq!(zombies.list[0].hit_flash_timer, 0.0);
        assert_eq!(zombies.list[1].hit_flash_timer, 0.0);
    }
}
