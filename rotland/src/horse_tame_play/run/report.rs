use super::*;

impl TameRun {
    /// Ends the run (`None` = pass). The run keeps its last state for the report.
    pub(super) fn finish(&mut self, reason: Option<String>) {
        log::info!("horse run ({:?}) ends at {:.1} s: {}", self.kind, self.elapsed, reason.as_deref().unwrap_or("pass"));
        self.phase = RunPhase::Done;
        self.fail = Some(reason.unwrap_or_default());
    }

    /// Ends the run as a failure (the player was downed or died during it).
    pub fn abort(&mut self, why: &str) {
        if self.phase != RunPhase::Done {
            self.finish(Some(why.to_string()));
        }
    }

    /// The pass rules for a finished run, checked in order (the first failure is the reason).
    pub fn verdict(&self) -> Result<(), String> {
        if let Some(reason) = self.fail.as_deref().filter(|r| !r.is_empty()) {
            return Err(reason.to_string());
        }
        if self.kind == RunKind::Home {
            return match self.home_secs {
                Some(_) if self.teleports == 0 => Ok(()),
                Some(_) => Err(format!("the horse teleported {} times", self.teleports)),
                None => Err("the home walk never ended inside the zone".to_string()),
            };
        }
        let secs = self.tame_secs.ok_or_else(|| "the horse was never tamed".to_string())?;
        if !(PASS_MIN_S..=PASS_MAX_S).contains(&secs) {
            return Err(format!("tamed after {secs:.1} s, need {PASS_MIN_S:.0}-{PASS_MAX_S:.0} s"));
        }
        let used = self.food_start.saturating_sub(self.food_left);
        if used != FOOD_NEEDED {
            return Err(format!("{used} food used, need exactly {FOOD_NEEDED}"));
        }
        if !self.twin_gone {
            return Err("its wild twin is still in the herd".to_string());
        }
        if self.follow_m < FOLLOW_NEED_M {
            return Err(format!("the horse followed only {:.1} m, need {FOLLOW_NEED_M:.0} m", self.follow_m));
        }
        Ok(())
    }

    /// The report lines for stdout (the PASS / FAIL line is the last one).
    pub fn report(&self) -> Vec<String> {
        let verdict_line = |kind: &str, verdict: Result<(), String>| match verdict {
            Ok(()) => format!("horse {kind}: PASS"),
            Err(reason) => format!("horse {kind}: FAIL: {reason}"),
        };
        if self.kind == RunKind::Home {
            let secs = self.home_secs.map_or("none".to_string(), |s| format!("{s:.1}"));
            let stat = format!("horse home: seconds={secs} distance={:.1} teleports={}", self.home_gap, self.teleports);
            return vec![stat, verdict_line("home", self.verdict())];
        }
        let used = self.food_start.saturating_sub(self.food_left);
        let secs = self.tame_secs.map_or("none".to_string(), |s| format!("{s:.1}"));
        let stat = format!(
            "horse tame: seconds={secs} food={used} trust={:.0} feeds={} twin_gone={} follow_m={:.1} max_approach_speed={:.2}",
            self.trust, self.feeds, self.twin_gone, self.follow_m, self.max_speed
        );
        vec![stat, verdict_line("tame", self.verdict())]
    }
}
