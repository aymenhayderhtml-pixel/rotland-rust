//! What a picked boon adds to a new run.

use super::config::{BoonDef, BoonKind};

/// The start bonuses of one picked boon.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StartBoon {
    /// Extra starting items as (item id, count).
    pub items: Vec<(String, u32)>,
    /// Extra XP in percent (0 when none).
    pub xp_percent: f32,
    /// True when a dog starts with the player.
    pub dog: bool,
}

/// Turns a picked boon into its start bonuses.
pub fn start_boon(def: &BoonDef) -> StartBoon {
    let mut out = StartBoon::default();
    match &def.kind {
        BoonKind::Item { item, count } => out.items.push((item.clone(), *count)),
        BoonKind::XpPercent { percent } => out.xp_percent = *percent,
        BoonKind::Dog => out.dog = true,
    }
    out
}
