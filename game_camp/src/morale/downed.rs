//! Downed camp members during night attacks (V10 P3 RG): down, help, countdown and death roll.

use super::config::MoraleConfig;
use super::state::{CampMorale, DownedMember};

impl CampMorale {
    /// Downs a member (only if still in the roster and not already downed).
    /// Returns true when they were newly downed.
    pub fn down_member(&mut self, id: &str, seconds: f32) -> bool {
        if self.member(id).is_none() || self.downed.iter().any(|d| d.id == id) {
            return false;
        }
        self.downed.push(DownedMember {
            id: id.to_string(),
            seconds_left: seconds.max(0.0),
        });
        true
    }

    /// Helps a downed member up. Returns true when one was helped.
    pub fn help_downed(&mut self, id: &str) -> bool {
        let before = self.downed.len();
        self.downed.retain(|d| d.id != id);
        self.downed.len() != before
    }

    /// The members waiting for help, with their countdown.
    pub fn downed_members(&self) -> &[DownedMember] {
        &self.downed
    }

    /// One frame of a breached night attack: every `downedEverySeconds` one more member in
    /// `candidates` is downed. Returns the newly downed id.
    pub fn siege_frame(
        &mut self,
        cfg: &MoraleConfig,
        dt: f32,
        breached_attack: bool,
        candidates: &[String],
    ) -> Option<String> {
        if !breached_attack {
            self.siege_timer = 0.0;
            return None;
        }
        self.siege_timer += dt.max(0.0);
        if self.siege_timer < cfg.downed_every_seconds {
            return None;
        }
        self.siege_timer = 0.0;
        let id = candidates
            .iter()
            .find(|id| self.member(id.as_str()).is_some() && !self.downed.iter().any(|d| &d.id == *id))?
            .clone();
        self.down_member(&id, cfg.downed_seconds);
        Some(id)
    }

    /// Counts the downed timers down by `dt`. When one runs out the death roll decides: a death
    /// removes the member and lowers everyone's morale, a survivor gets back up.
    /// Returns the ids of the members who died.
    pub fn tick_downed(&mut self, cfg: &MoraleConfig, dt: f32, mut roll: impl FnMut() -> f32) -> Vec<String> {
        if self.downed.is_empty() {
            return Vec::new();
        }
        for d in &mut self.downed {
            d.seconds_left -= dt.max(0.0);
        }
        let expired: Vec<String> = self
            .downed
            .iter()
            .filter(|d| d.seconds_left <= 0.0)
            .map(|d| d.id.clone())
            .collect();
        let mut died = Vec::new();
        for id in expired {
            let gone = self.resolve_downed(cfg, &id, false, roll());
            self.downed.retain(|d| d.id != id);
            if gone {
                died.push(id);
            }
        }
        for m in &mut self.members {
            m.morale = (m.morale - cfg.loss.death * died.len() as f32).clamp(0.0, cfg.max);
        }
        died
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> MoraleConfig {
        MoraleConfig::from_repo().expect("data/camp_morale.json loads")
    }

    fn roster(c: &MoraleConfig) -> CampMorale {
        let mut r = CampMorale::default();
        r.add_member(c, "m1", "medic", Vec::new());
        r.add_member(c, "m2", "farmer", Vec::new());
        r
    }

    #[test]
    fn downed_member_is_helped_up() {
        let c = cfg();
        let mut r = roster(&c);
        assert!(r.down_member("m1", 5.0));
        assert!(!r.down_member("m1", 5.0), "already downed");
        assert_eq!(r.downed_members().len(), 1);
        assert!(r.help_downed("m1"));
        assert!(r.downed_members().is_empty());
        assert_eq!(r.members.len(), 2, "helping never removes a member");
    }

    #[test]
    fn countdown_dies_unhelped_and_survives_when_lucky() {
        let c = cfg();
        let mut r = roster(&c);
        r.down_member("m1", 1.0);
        assert!(r.tick_downed(&c, 0.5, || 0.0).is_empty(), "still counting");
        // A roll under the death chance kills (medic has no death bonus: 0.3).
        let died = r.tick_downed(&c, 0.6, || 0.0);
        assert_eq!(died, vec!["m1".to_string()]);
        assert!(r.member("m1").is_none());

        let mut lucky = roster(&c);
        lucky.down_member("m2", 1.0);
        assert!(lucky.tick_downed(&c, 1.0, || 0.99).is_empty());
        assert_eq!(lucky.downed_members().len(), 0);
        assert!(lucky.member("m2").is_some(), "a survivor gets back up");
    }

    #[test]
    fn breach_downs_one_member_per_interval() {
        let c = cfg();
        let mut r = roster(&c);
        let ids = vec!["m1".to_string(), "m2".to_string()];
        assert!(r.siege_frame(&c, 1.0, false, &ids).is_none(), "no attack: nothing");
        assert!(r.siege_frame(&c, c.downed_every_seconds - 0.1, true, &ids).is_none());
        assert_eq!(r.siege_frame(&c, 0.2, true, &ids), Some("m1".to_string()));
        assert_eq!(r.siege_frame(&c, c.downed_every_seconds + 0.1, true, &ids), Some("m2".to_string()));
        assert!(r.siege_frame(&c, c.downed_every_seconds + 0.1, true, &ids).is_none(), "nobody left");
    }
}
