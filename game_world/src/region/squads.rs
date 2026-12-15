//! Player squads on missions (v3 W3). Skeleton by Claude 2026-12-15; W3-SQUADS adds the rules.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Squad {
    pub from: String,
    pub to: String,
    pub size: u32,
    /// "attack", "defend" or "scout".
    pub mission: String,
    /// Days until it arrives / resolves.
    pub days_left: u32,
}
