//! Pure judge for `--pen-run=horse|dog` (R59-04): one scripted camp night with the animal in its pen.
//!
//! R59-05 feeds `step` once per frame. This file has no game code, so it can be tested alone.

use super::squad_flags::PenAnimal;

// new: DECISIONS 2026-12-04 (scripted pen run under 3 min)
pub const RUN_LIMIT_S: f32 = 150.0;

/// The state of one scripted pen run for a horse or a dog.
#[derive(Clone, Debug, PartialEq)]
pub struct PenRun {
    pub animal: PenAnimal,
    pub elapsed: f32,
    pub attack_seen: bool,
    pub inside_seen: bool,
    pub bitten_inside: bool,
    pub out_seen: bool,
    /// Health when the attack first started (None until then).
    pub hp_before: Option<f32>,
    pub hp_after: f32,
    /// Max health of the animal, stored at the first attack frame.
    pub max: f32,
    /// Health on the previous frame (None on the first). The feed uses it to see a bite.
    pub last_hp: Option<f32>,
    pub reported: bool,
    done: bool,
}

impl PenRun {
    /// A fresh run for `animal`.
    pub fn new(animal: PenAnimal) -> Self {
        Self {
            animal,
            elapsed: 0.0,
            attack_seen: false,
            inside_seen: false,
            bitten_inside: false,
            out_seen: false,
            hp_before: None,
            hp_after: 0.0,
            max: 0.0,
            last_hp: None,
            reported: false,
            done: false,
        }
    }

    /// Advances the run by one frame. `inside_pen` is true while the animal stands in its pen.
    pub fn step(
        &mut self,
        dt: f32,
        attack_active: bool,
        inside_pen: bool,
        bitten_while_inside: bool,
        hp: f32,
        max: f32,
    ) {
        if self.done {
            return;
        }
        self.elapsed += dt;
        if attack_active && !self.attack_seen {
            self.attack_seen = true;
            self.hp_before = Some(hp);
            self.max = max;
        }
        self.inside_seen |= inside_pen && attack_active;
        self.bitten_inside |= bitten_while_inside && inside_pen;
        if self.inside_seen {
            self.out_seen |= !inside_pen && !attack_active;
        }
        self.hp_after = hp;
        if self.out_seen || self.elapsed >= RUN_LIMIT_S {
            self.done = true;
        }
    }

    /// True once the animal came out after the attack, or the 150 s limit passed.
    pub fn is_done(&self) -> bool {
        self.done
    }

    /// Checks every goal, naming the first one that failed.
    pub fn verdict(&self) -> Result<(), String> {
        if !self.attack_seen {
            return Err(format!("no attack in {RUN_LIMIT_S:.0} s"));
        }
        if !self.inside_seen {
            return Err("animal never went into its pen".to_string());
        }
        if self.bitten_inside {
            return Err("animal was bitten inside the pen".to_string());
        }
        let before = self.hp_before.unwrap_or(0.0);
        if before < self.max && self.hp_after <= before {
            return Err("animal did not heal in the pen".to_string());
        }
        Ok(())
    }

    /// Two console lines: the run summary and its PASS / FAIL verdict.
    pub fn report(&self) -> Vec<String> {
        let before = self.hp_before.unwrap_or(0.0);
        let summary = format!(
            "pen run: animal={} t={:.1} inside={} bitten_inside={} hp={:.0}->{:.0}",
            self.animal.key(),
            self.elapsed,
            self.inside_seen,
            self.bitten_inside,
            before,
            self.hp_after,
        );
        let verdict = match self.verdict() {
            Ok(()) => "pen run: PASS".to_string(),
            Err(why) => format!("pen run: FAIL: {why}"),
        };
        vec![summary, verdict]
    }
}
