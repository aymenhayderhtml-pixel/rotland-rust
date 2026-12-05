//! Night stars (R75): how many show and how bright, from `data/stars.json`.
//! Stars fade in as the sun sinks and are hidden by cloud cover (rain counts as cover).

use std::sync::OnceLock;

use serde::Deserialize;

/// The whole of `data/stars.json`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StarsData {
    /// Sun height (y of the direction toward the sun) where stars start to show.
    pub sun_fade_start: f32,
    /// Sun height where they are fully on (below `sun_fade_start`).
    pub sun_fade_end: f32,
    /// How much cloud cover hides them: 1 = clouds at full cover hide every star.
    pub cloud_hide: f32,
    /// Grid cells per radian of sky (higher = more, smaller stars).
    pub density: f32,
    /// Share of grid cells that hold a star (0..1).
    pub chance: f32,
    /// Star size in grid cells.
    pub radius: f32,
    /// Brightness of the brightest stars.
    pub brightness: f32,
    /// Star colour (linear-ish rgb, 0..1): a cool white.
    pub tint: [f32; 3],
}

impl Default for StarsData {
    /// The values as written in `data/stars.json` (used if the file cannot be read).
    fn default() -> Self {
        Self {
            sun_fade_start: 0.04,       // data: stars.json sun_fade_start
            sun_fade_end: -0.10,        // data: stars.json sun_fade_end
            cloud_hide: 0.9,            // data: stars.json cloud_hide
            density: 240.0,             // data: stars.json density
            chance: 0.006,              // data: stars.json chance
            radius: 0.16,               // data: stars.json radius
            brightness: 1.6,            // data: stars.json brightness
            tint: [0.85, 0.9, 1.0],     // data: stars.json tint
        }
    }
}

impl StarsData {
    /// Reads `data/stars.json` from the repo.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/stars.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("could not read {}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("could not parse {}: {e}", path.display()))
    }

    /// Star visibility 0..1: night (from the sun's height) times the part of the sky the clouds leave.
    pub fn visibility(&self, sun_height: f32, cloud_cover: f32) -> f32 {
        let span = (self.sun_fade_start - self.sun_fade_end).max(1e-4);
        let t = ((sun_height - self.sun_fade_end) / span).clamp(0.0, 1.0);
        let night = 1.0 - t * t * (3.0 - 2.0 * t);
        let clear = 1.0 - self.cloud_hide.clamp(0.0, 1.0) * cloud_cover.clamp(0.0, 1.0);
        (night * clear).clamp(0.0, 1.0)
    }

    /// The sky uniform values for stars: `stars` = [visibility, density, chance, radius],
    /// `star_tint` = [r, g, b, brightness].
    pub fn uniforms(&self, visibility: f32) -> ([f32; 4], [f32; 4]) {
        let [r, g, b] = self.tint;
        (
            [visibility, self.density, self.chance, self.radius],
            [r, g, b, self.brightness],
        )
    }
}

/// The star numbers read once per run (falls back to the built-in values).
pub fn cached() -> &'static StarsData {
    static LOOK: OnceLock<StarsData> = OnceLock::new();
    LOOK.get_or_init(|| match StarsData::from_repo() {
        Ok(data) => data,
        Err(e) => {
            log::warn!("stars.json: {e}; using built-in values");
            StarsData::default()
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repo_file_matches_the_built_in_values() {
        assert_eq!(StarsData::from_repo().expect("data/stars.json reads"), StarsData::default());
    }

    #[test]
    fn stars_are_off_by_day_and_full_at_night() {
        let s = StarsData::default();
        assert_eq!(s.visibility(0.5, 0.0), 0.0, "sun high");
        assert!((s.visibility(-0.5, 0.0) - 1.0).abs() < 1e-6, "sun well below the horizon");
        let dusk = s.visibility(-0.03, 0.0);
        assert!(dusk > 0.0 && dusk < 1.0, "fades in at dusk");
    }

    #[test]
    fn clouds_and_rain_hide_stars() {
        let s = StarsData::default();
        let clear = s.visibility(-0.5, 0.0);
        let overcast = s.visibility(-0.5, 1.0);
        assert!(overcast < clear);
        assert!((overcast - (1.0 - s.cloud_hide)).abs() < 1e-6);
    }

    #[test]
    fn uniforms_keep_their_order() {
        let (a, b) = StarsData::default().uniforms(0.5);
        assert_eq!(a, [0.5, 240.0, 0.006, 0.16]);
        assert_eq!(b, [0.85, 0.9, 1.0, 1.6]);
    }
}
