//! Spitter special zombie (V10 Z1): it stops at range, winds up, then spits an acid blob.
//! The blob and the puddle it leaves live in `acid.rs`; this file is only the attack state machine.

use glam::Vec3;

use super::specials::{
    opt_dir, Phase, SpecialDirective, SpecialPose, SpecialSpit, SpecialState, SpitterConfig,
    TickCtx,
};

impl SpecialState {
    pub(super) fn tick_spitter(
        &mut self,
        cfg: &SpitterConfig,
        ctx: TickCtx,
    ) -> SpecialDirective {
        match self.phase {
            Phase::Idle => {
                if ctx.los
                    && self.cooldown <= 0.0
                    && (cfg.min_range..=cfg.spit_range).contains(&ctx.dist)
                {
                    self.phase = Phase::SpitterWindup;
                    self.timer = f64::from(cfg.windup_seconds);
                }
                SpecialDirective::default()
            }
            Phase::SpitterWindup => {
                self.timer -= ctx.dt_f64;
                if self.timer <= ctx.eps {
                    return self.spit_acid(cfg, ctx);
                }
                SpecialDirective {
                    velocity: Some(Vec3::ZERO),
                    face: opt_dir(ctx.to_player),
                    pose: SpecialPose::Windup,
                    ..SpecialDirective::default()
                }
            }
            Phase::SpitterRecover => {
                self.timer -= ctx.dt_f64;
                if self.timer <= ctx.eps {
                    self.phase = Phase::Idle;
                    self.timer = 0.0;
                    self.cooldown = f64::from(cfg.cooldown_seconds);
                }
                SpecialDirective {
                    velocity: Some(Vec3::ZERO),
                    pose: SpecialPose::Recover,
                    vulnerable: true,
                    ..SpecialDirective::default()
                }
            }
            _ => SpecialDirective::default(),
        }
    }

    /// Launches the blob once, then recovers. The caller turns `spit` into a flying [`AcidBlob`].
    ///
    /// [`AcidBlob`]: super::acid::AcidBlob
    fn spit_acid(&mut self, cfg: &SpitterConfig, ctx: TickCtx) -> SpecialDirective {
        self.phase = Phase::SpitterRecover;
        self.timer = f64::from(cfg.recover_seconds);
        let travel = if cfg.blob_speed > 0.0 {
            ctx.dist / cfg.blob_speed
        } else {
            0.0
        };
        SpecialDirective {
            velocity: Some(Vec3::ZERO),
            face: opt_dir(ctx.to_player),
            pose: SpecialPose::Spit,
            spit: Some(SpecialSpit {
                target: ctx.player,
                damage: cfg.blob_damage,
                travel_seconds: travel.max(0.0),
                puddle_radius: cfg.puddle_radius,
                puddle_seconds: cfg.puddle_seconds,
                player_dps: cfg.player_dps,
                zombie_dps: cfg.zombie_dps,
            }),
            ..SpecialDirective::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zombie::specials::{SpecialConfig, SpecialKind};

    const DT: f32 = 0.016;

    fn cfg() -> SpecialConfig {
        SpecialConfig::from_repo().expect("data/special_zombies.json loads")
    }

    #[test]
    fn from_id_maps_the_new_specials() {
        assert_eq!(SpecialKind::from_id("spitter"), Some(SpecialKind::Spitter));
        assert_eq!(SpecialKind::from_id("riot"), Some(SpecialKind::Riot));
        assert_eq!(SpecialKind::from_id("walker"), None);
    }

    #[test]
    fn spitter_and_riot_numbers_come_from_data() {
        let cfg = cfg();
        assert!(cfg.spitter.spit_range > cfg.spitter.min_range);
        assert!(cfg.spitter.puddle_radius > 0.0);
        assert!(cfg.spitter.blob_speed > 0.0);
        assert!((cfg.riot.body_damage_mult - 0.25).abs() < 1e-5);
        assert!((cfg.riot.head_damage_mult - 1.0).abs() < 1e-5);
    }

    #[test]
    fn spitter_winds_up_then_spits_once_at_range() {
        let cfg = cfg();
        let mut state = SpecialState::new(SpecialKind::Spitter);
        let player = Vec3::new(cfg.spitter.spit_range * 0.5, 0.0, 0.0);
        let mut spits = 0;
        let mut saw_windup = false;
        for _ in 0..400 {
            let d = state.tick(&cfg, Vec3::ZERO, player, true, false, DT, 0.0);
            if d.pose == SpecialPose::Windup {
                saw_windup = true;
            }
            if let Some(spit) = d.spit {
                spits += 1;
                assert_eq!(spit.target, player);
                assert!(spit.travel_seconds > 0.0);
            }
        }
        assert!(saw_windup, "the spitter winds up before spitting");
        assert_eq!(spits, 1, "one spit per cooldown");
    }

    #[test]
    fn spitter_does_not_spit_out_of_range_or_without_sight() {
        let cfg = cfg();
        let mut state = SpecialState::new(SpecialKind::Spitter);
        let far = Vec3::new(cfg.spitter.spit_range + 5.0, 0.0, 0.0);
        for _ in 0..200 {
            assert!(state.tick(&cfg, Vec3::ZERO, far, true, false, DT, 0.0).spit.is_none());
        }
        let near = Vec3::new(cfg.spitter.spit_range * 0.5, 0.0, 0.0);
        for _ in 0..200 {
            assert!(state.tick(&cfg, Vec3::ZERO, near, false, false, DT, 0.0).spit.is_none());
        }
    }
}
