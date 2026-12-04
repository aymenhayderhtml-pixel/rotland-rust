//! Squad and pen test flags (R59-04): `--horse-hp-frac`, `--dog-hp-frac`, `--downed-recruit`, `--pen-run`.
//!
//! Only the parsers and the flag readers live here. The setup is in `apply.rs` and `tick.rs`,
//! the pure pen run judge is in `pen_run.rs`. `--horse-hp` keeps its old 0-100 meaning (R53-01),
//! so the new horse flag is `--horse-hp-frac`.

use engine::EngineArgs;

/// Every `--pen-run=` animal, as the warning lists them.
pub const PEN_RUN_NAMES: &str = "horse|dog";

/// The animal a scripted `--pen-run=` check watches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PenAnimal {
    Horse,
    Dog,
}

impl PenAnimal {
    /// The name as typed on the command line and printed in the report.
    pub fn key(self) -> &'static str {
        match self {
            Self::Horse => "horse",
            Self::Dog => "dog",
        }
    }
}

/// Parses `PEN_RUN_NAMES` (case-insensitive). Anything else is `None`.
pub fn parse_pen_run(raw: &str) -> Option<PenAnimal> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "horse" => Some(PenAnimal::Horse),
        "dog" => Some(PenAnimal::Dog),
        _ => None,
    }
}

/// Parses a health fraction from `0.0` to `1.0`. Rejects anything outside that range or non-numeric.
pub fn parse_hp_frac(raw: &str) -> Option<f32> {
    raw.trim().parse::<f32>().ok().filter(|v| (0.0..=1.0).contains(v))
}

/// Reads `--horse-hp-frac=<0..1>` or `--dog-hp-frac=<0..1>` (`name` is the flag). Warns on a bad value.
pub fn hp_frac_flag(args: &EngineArgs, name: &str) -> Option<f32> {
    args.value(name).and_then(|raw| {
        let parsed = parse_hp_frac(raw);
        if parsed.is_none() {
            log::warn!("{name}: '{raw}' is not a fraction from 0 to 1, ignored");
        }
        parsed
    })
}

/// Reads `--pen-run=horse|dog`. Warns on an unknown animal.
pub fn pen_run_flag(args: &EngineArgs) -> Option<PenAnimal> {
    args.value("--pen-run").and_then(|raw| {
        let parsed = parse_pen_run(raw);
        if parsed.is_none() {
            log::warn!("--pen-run: unknown animal '{raw}' (expected {PEN_RUN_NAMES})");
        }
        parsed
    })
}
