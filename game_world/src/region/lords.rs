//! Horde Lords (v3 Wave 4): named elite zombies that lead big hordes on the region map.
//! Skeleton by Claude 2026-12-15; W4-LORDS fills the rules.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HordeLord {
    pub name: String,
    /// Territory id where the lord's horde is now.
    pub territory: String,
    /// Live-boss strength scale (1.0 = base).
    pub strength: f32,
}
