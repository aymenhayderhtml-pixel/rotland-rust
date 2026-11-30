//! The hull outline at the water line, used for the depth "lid" that keeps the water out of a floating
//! boat (R50-11). Boat-local coordinates: `along` is toward the bow (+), `across` is to starboard (+).
//! The widths come from measured stations (`data/boat_hull.json`), not from a formula, because the
//! real waterline is narrower than the middle beam and both boat models share it.

use glam::Vec2;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HullShape {
    pub station_spacing_m: f32,
    /// Half beam at each station, from the stern tip (first) to the bow tip (last).
    pub waterline_half_beam_m: Vec<f32>,
    pub lid_above_water_m: f32,
}

impl Default for HullShape {
    fn default() -> Self {
        // data: data/boat_hull.json (same values)
        Self {
            station_spacing_m: 0.2,
            waterline_half_beam_m: vec![
                0.054, 0.172, 0.35, 0.359, 0.398, 0.419, 0.472, 0.501, 0.554, 0.52, 0.524, 0.524, 0.429, 0.347,
                0.251, 0.219, 0.157, 0.07, 0.032,
            ],
            lid_above_water_m: 0.06,
        }
    }
}

impl HullShape {
    /// Reads `data/boat_hull.json`.
    pub fn from_repo() -> Result<Self, Box<dyn std::error::Error>> {
        let text = std::fs::read_to_string(paths::repo_path("data/boat_hull.json"))?;
        Ok(serde_json::from_str(&text)?)
    }

    /// Along-boat position of station `i`, from the stern tip.
    pub fn station_along(&self, i: usize) -> f32 {
        let last = self.waterline_half_beam_m.len().saturating_sub(1) as f32;
        -0.5 * last * self.station_spacing_m + i as f32 * self.station_spacing_m
    }

    /// Half beam at the water line at `along` (linear between stations, 0 beyond the tips).
    pub fn half_beam_at(&self, along: f32) -> f32 {
        let n = self.waterline_half_beam_m.len();
        if n < 2 {
            return 0.0;
        }
        let f = (along - self.station_along(0)) / self.station_spacing_m;
        if f < -1e-3 || f > (n - 1) as f32 + 1e-3 {
            return 0.0;
        }
        let f = f.max(0.0);
        let i = (f.floor() as usize).min(n - 2);
        let t = f - i as f32;
        self.waterline_half_beam_m[i] * (1.0 - t) + self.waterline_half_beam_m[i + 1] * t
    }

    /// The lid outline: a convex loop from the stern to the bow on starboard and back on port, at the
    /// stations of the table. Fan it from the boat centre to draw the lid.
    pub fn lid_outline(&self) -> Vec<Vec2> {
        let n = self.waterline_half_beam_m.len();
        let mut pts: Vec<Vec2> = (0..n)
            .map(|i| Vec2::new(self.station_along(i), self.waterline_half_beam_m[i]))
            .collect();
        pts.extend((0..n).rev().map(|i| Vec2::new(self.station_along(i), -self.waterline_half_beam_m[i])));
        pts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r50_11_lid_points_are_the_table_stations() {
        let shape = HullShape::default();
        let pts = shape.lid_outline();
        let n = shape.waterline_half_beam_m.len();
        assert_eq!(pts.len(), 2 * n);
        assert!((pts[0].x + 1.8).abs() < 1e-5, "stern tip at -1.8 m, got {}", pts[0].x);
        assert!((pts[n - 1].x - 1.8).abs() < 1e-5, "bow tip at 1.8 m, got {}", pts[n - 1].x);
        // Starboard points mirror port points at the same station.
        for i in 0..n {
            let s = pts[i];
            let p = pts[2 * n - 1 - i];
            assert!((s.x - p.x).abs() < 1e-6 && (s.y + p.y).abs() < 1e-6, "station {i} not mirrored");
        }
    }

    #[test]
    fn r50_11_lid_outline_is_inside_the_measured_hull() {
        // The table is 0.9 of the narrower of the two measured waterline sections (rowing and motor),
        // so the lid stays inside both boats' real water line outline at every station.
        let shape = HullShape::default();
        let rowing_measured: [f32; 19] = [0.191, 0.303, 0.389, 0.442, 0.466, 0.524, 0.557, 0.615, 0.615, 0.578, 0.582, 0.582, 0.477, 0.385, 0.279, 0.243, 0.174, 0.078, 0.035];
        let motor_measured: [f32; 19] = [0.060, 0.191, 0.399, 0.399, 0.442, 0.466, 0.524, 0.557, 0.697, 0.607, 0.608, 0.592, 0.574, 0.477, 0.385, 0.366, 0.279, 0.174, 0.115];
        for (i, &lid) in shape.waterline_half_beam_m.iter().enumerate() {
            let real = rowing_measured[i].min(motor_measured[i]);
            assert!(lid <= 0.9 * real + 1e-3, "station {i}: lid {lid} above 0.9 of {real}");
        }
    }

    #[test]
    fn r50_11_half_beam_is_zero_past_the_tips_and_interpolates_between_stations() {
        let shape = HullShape::default();
        assert_eq!(shape.half_beam_at(-2.5), 0.0);
        assert_eq!(shape.half_beam_at(2.5), 0.0);
        let a = shape.station_along(8);
        let b = shape.station_along(9);
        let mid = shape.half_beam_at(0.5 * (a + b));
        let expect = 0.5 * (shape.waterline_half_beam_m[8] + shape.waterline_half_beam_m[9]);
        assert!((mid - expect).abs() < 1e-5, "mid {mid} vs {expect}");
    }
}
