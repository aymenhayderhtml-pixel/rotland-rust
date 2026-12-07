use serde::{Deserialize, Serialize};

/// What happens on death.
/// Matches `scripts/Difficulty/DeathRule.cs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(Default)]
pub enum DeathRule {
    #[default]
    LoseAll,
    KeepHalf,
    KeepAll,
}


fn default_multiplier() -> f32 {
    1.0
}

/// Multipliers and death rules for world difficulty.
/// Port of `scripts/Difficulty/WorldDifficulty.cs` and `DifficultySettings.cs` (SaveId: "difficulty").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DifficultySaveData {
    #[serde(default = "default_multiplier")]
    pub zombies: f32,
    #[serde(default = "default_multiplier")]
    pub loot: f32,
    #[serde(default = "default_multiplier")]
    pub damage: f32,
    #[serde(default)]
    pub death: DeathRule,
}

impl Default for DifficultySaveData {
    fn default() -> Self {
        Self {
            zombies: 1.0,
            loot: 1.0,
            damage: 1.0,
            death: DeathRule::LoseAll,
        }
    }
}

impl DifficultySaveData {
    pub fn new(zombies: f32, loot: f32, damage: f32, death: DeathRule) -> Self {
        Self {
            zombies,
            loot,
            damage,
            death,
        }
    }

    /// Returns "Relaxed", "Normal", "Hard", or "Custom" matching `DifficultySettings.Label()`.
    pub fn label(&self) -> &'static str {
        const EPS: f32 = 0.001;
        if (self.zombies - 0.5).abs() < EPS
            && (self.loot - 1.5).abs() < EPS
            && (self.damage - 0.5).abs() < EPS
            && self.death == DeathRule::KeepAll
        {
            "Relaxed"
        } else if (self.zombies - 1.0).abs() < EPS
            && (self.loot - 1.0).abs() < EPS
            && (self.damage - 1.0).abs() < EPS
            && self.death == DeathRule::LoseAll
        {
            "Normal"
        } else if (self.zombies - 1.5).abs() < EPS
            && (self.loot - 0.75).abs() < EPS
            && (self.damage - 1.5).abs() < EPS
            && self.death == DeathRule::LoseAll
        {
            "Hard"
        } else {
            "Custom"
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde::Deserialize;

    use super::*;
    use crate::file::SaveFile;
    use crate::slots::Slots;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct DifficultyJson {
        default_preset: String,
        presets: Vec<PresetJson>,
    }

    #[derive(Deserialize)]
    struct PresetJson {
        id: String,
        name: String,
        zombies: f32,
        loot: f32,
        damage: f32,
        death: String,
    }

    struct TempDirGuard(PathBuf);

    impl TempDirGuard {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "rotland_difficulty_test_{}_{}",
                std::process::id(),
                name
            ));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).expect("create temp test dir");
            Self(path)
        }
    }

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn save_slot_label_matches_difficulty_presets() {
        let json_path = paths::repo_path("data/difficulty.json");
        let raw = std::fs::read_to_string(&json_path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", json_path.display()));
        let config: DifficultyJson =
            serde_json::from_str(&raw).expect("parse data/difficulty.json");
        assert!(!config.presets.is_empty(), "difficulty.json has no presets");

        let temp = TempDirGuard::new("presets");
        let slots = Slots::new(&temp.0);

        for preset in &config.presets {
            let death: DeathRule = serde_json::from_value(serde_json::Value::String(
                preset.death.clone(),
            ))
            .unwrap_or_else(|e| panic!("invalid death rule '{}': {e}", preset.death));
            let data = DifficultySaveData::new(preset.zombies, preset.loot, preset.damage, death);
            assert_eq!(
                data.label(),
                preset.name,
                "DifficultySaveData::label mismatch for preset '{}'",
                preset.id
            );

            let mut save = SaveFile::new();
            save.systems.difficulty = Some(data);
            slots.write(1, &save).expect("write slot 1");
            let info = slots.info(1);
            assert_eq!(
                info.difficulty, preset.name,
                "Slots::info difficulty label mismatch for preset '{}'",
                preset.id
            );
        }

        let default_preset = config
            .presets
            .iter()
            .find(|p| p.id == config.default_preset)
            .expect("defaultPreset exists in presets");
        let mut save_none = SaveFile::new();
        save_none.systems.difficulty = None;
        slots.write(2, &save_none).expect("write slot 2");
        assert_eq!(slots.info(2).difficulty, default_preset.name);

        let custom = DifficultySaveData::new(1.75, 1.0, 1.0, DeathRule::LoseAll);
        assert_eq!(custom.label(), "Custom");
        let mut save_custom = SaveFile::new();
        save_custom.systems.difficulty = Some(custom);
        slots.write(3, &save_custom).expect("write slot 3");
        assert_eq!(slots.info(3).difficulty, "Custom");
    }
}
