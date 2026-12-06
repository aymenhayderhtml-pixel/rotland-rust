//! S16 siege learning: remembers which camp sides took hits and lacked defence,
//! predicts the next siege's main approach side, and formats the pre-siege hint text.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Four cardinal sides of the camp wall ring (`North = -Z`, `East = +X`, `South = +Z`, `West = -X`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SiegeSide {
    North = 0,
    East = 1,
    South = 2,
    West = 3,
}

impl SiegeSide {
    /// Tie-break order when sides have identical scores (prefers East, matching default hint).
    const TIE_ORDER: [Self; 4] = [Self::East, Self::South, Self::West, Self::North];

    /// Parses `"north"`, `"east"`, `"south"`, or `"west"` (case-insensitive).
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "north" => Some(Self::North),
            "east" => Some(Self::East),
            "south" => Some(Self::South),
            "west" => Some(Self::West),
            _ => None,
        }
    }

    /// Lowercase key matching `data/horde_tactics.json` `learning.sideLabels`.
    pub fn key(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::East => "east",
            Self::South => "south",
            Self::West => "west",
        }
    }

    /// Index in `0..4`.
    pub fn index(self) -> usize {
        self as usize
    }

    /// Nearest side for a camp-local `(x, z)` offset.
    pub fn from_local(x: f32, z: f32) -> Self {
        if x.abs() >= z.abs() {
            if x >= 0.0 { Self::East } else { Self::West }
        } else if z >= 0.0 {
            Self::South
        } else {
            Self::North
        }
    }
}

/// Learning weights and hint templates loaded from `data/horde_tactics.json` (`learning` block).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SiegeLearningConfig {
    pub focus_share: f32,
    pub max_focus_share: f32,
    pub min_focus_share: f32,
    pub hit_weight: f32,
    pub weakness_weight: f32,
    pub side_decay: f32,
    pub hint_template: String,
    pub side_labels: HashMap<String, String>,
}

impl Default for SiegeLearningConfig {
    fn default() -> Self {
        let side_labels = HashMap::from([
            ("north".to_string(), "north gate".to_string()),
            ("east".to_string(), "east gate".to_string()),
            ("south".to_string(), "south gate".to_string()),
            ("west".to_string(), "west gate".to_string()),
        ]);
        Self {
            focus_share: 0.55,     // data: horde_tactics.json learning.focusShare
            max_focus_share: 0.70, // data: horde_tactics.json learning.maxFocusShare
            min_focus_share: 0.25, // data: horde_tactics.json learning.minFocusShare
            hit_weight: 1.0,       // data: horde_tactics.json learning.hitWeight
            weakness_weight: 1.5,  // data: horde_tactics.json learning.weaknessWeight
            side_decay: 0.65,      // data: horde_tactics.json learning.sideDecay
            hint_template: "They are coming from the {side}".to_string(),
            side_labels,
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct HordeTacticsLearningWrapper {
    learning: SiegeLearningConfig,
}

impl SiegeLearningConfig {
    /// Loads the `learning` block from `data/horde_tactics.json`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/horde_tactics.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let parsed: HordeTacticsLearningWrapper = serde_json::from_str(&text)
            .map_err(|e| format!("failed to parse {}: {e}", path.display()))?;
        Ok(parsed.learning)
    }

    /// Formats the pre-siege direction hint for `side` (e.g. `"They are coming from the east gate"`).
    pub fn format_hint(&self, side: SiegeSide) -> String {
        let label = self
            .side_labels
            .get(side.key())
            .map(String::as_str)
            .unwrap_or_else(|| side.key());
        self.hint_template.replace("{side}", label)
    }

    /// Clamped share of siege attackers sent from the focus side (never 100%).
    pub fn clamped_focus_share(&self) -> f32 {
        // new: DECISIONS 2026-12-06 (hard upper cap < 1.0 so sieges never send 100% from one side)
        let cap = self.max_focus_share.clamp(self.min_focus_share, 0.85);
        self.focus_share.clamp(self.min_focus_share, cap)
    }
}

/// Persistent memory of past sieges saved inside `CampNightsSave`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SiegeMemory {
    pub side_hits: [f32; 4],
    pub side_undefended: [f32; 4],
    pub last_focus: Option<SiegeSide>,
    pub next_focus: Option<SiegeSide>,
    pub sieges_recorded: u32,
}

impl SiegeMemory {
    /// Picks the side the next siege should favour based on past hits, past lack of defence,
    /// and current live defence weakness.
    pub fn pick_focus(&self, live_defences: &[f32; 4], cfg: &SiegeLearningConfig) -> SiegeSide {
        let max_def = live_defences
            .iter()
            .copied()
            .fold(0.0_f32, f32::max);
        let mut best_side = SiegeSide::East;
        let mut best_score = f32::NEG_INFINITY;

        for side in SiegeSide::TIE_ORDER {
            let i = side.index();
            let live_weakness = (max_def - live_defences[i]).max(0.0);
            let score = self.side_hits[i] * cfg.hit_weight
                + (self.side_undefended[i] + live_weakness) * cfg.weakness_weight;
            // new: DECISIONS 2026-12-06 (tie margin avoids float jitter switching sides arbitrarily)
            if score > best_score + 1e-4 {
                best_score = score;
                best_side = side;
            }
        }
        best_side
    }

    /// Records the finished siege's hit pressure and undefended durations, decays old memory,
    /// and chooses `next_focus` for the following siege.
    pub fn record_siege(
        &mut self,
        hits: [f32; 4],
        undefended: [f32; 4],
        live_defences: &[f32; 4],
        cfg: &SiegeLearningConfig,
    ) {
        let decay = cfg.side_decay.clamp(0.0, 0.99);
        let hit_norm = hits.iter().copied().fold(0.0_f32, f32::max).max(1.0);
        let undef_norm = undefended.iter().copied().fold(0.0_f32, f32::max).max(1.0);

        for i in 0..4 {
            self.side_hits[i] = self.side_hits[i] * decay + (hits[i].max(0.0) / hit_norm);
            self.side_undefended[i] =
                self.side_undefended[i] * decay + (undefended[i].max(0.0) / undef_norm);
        }
        self.last_focus = self.next_focus;
        self.sieges_recorded = self.sieges_recorded.saturating_add(1);
        self.next_focus = Some(self.pick_focus(live_defences, cfg));
    }
}
