//! Golden picture check (R71): compares the new pictures with `tests/golden/*.png` and checks that the
//! ground is still green. Limits live in `data/golden_check.json`.
//!
//! `rotland --golden-check [--golden=<dir>] --new=<dir>` prints one line per picture and exits 0 (all
//! pass) or 1. It never opens a window.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::picture::{self, Picture, Region};
use super::value_of;

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GoldenConfig {
    /// Picture names (without `.png`), in the order they are checked.
    pub pictures: Vec<String>,
    /// A channel may differ by this much before a pixel counts as changed.
    pub pixel_tolerance: u8,
    /// Share of pixels that may change before the picture fails.
    pub max_changed_fraction: f32,
    /// Where the ground is, as fractions `[x0, y0, x1, y1]` of the picture.
    pub ground_region: [f32; 4],
    /// Share of ground pixels that must be green-dominant.
    pub ground_green_min: f32,
    /// Sample every n-th pixel for the ground check.
    pub sample_step: u32,
    /// Per-picture changes to the ground check (a picture with no grass in the default box, or a
    /// picture too dark for a green test). Keys are picture names.
    #[serde(default)]
    pub overrides: BTreeMap<String, GroundOverride>,
}

/// Changes to the ground check for one picture. Absent fields keep the defaults.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GroundOverride {
    pub ground_region: Option<[f32; 4]>,
    pub ground_green_min: Option<f32>,
}

impl GoldenConfig {
    /// The ground box and the green minimum that apply to one picture.
    pub fn ground_for(&self, name: &str) -> (Region, f32) {
        let o = self.overrides.get(name);
        let region = o.and_then(|o| o.ground_region).unwrap_or(self.ground_region);
        let min = o.and_then(|o| o.ground_green_min).unwrap_or(self.ground_green_min);
        (Region(region), min)
    }
}

/// Reads `data/golden_check.json`.
pub fn load_config() -> Result<GoldenConfig, String> {
    let path = paths::repo_path("data/golden_check.json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The result for one picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub name: String,
    pub changed_fraction: f32,
    pub max_delta: u8,
    pub ground_green: f32,
    /// Empty when the picture passes; otherwise one line per problem.
    pub problems: Vec<String>,
}

impl Outcome {
    pub fn passed(&self) -> bool {
        self.problems.is_empty()
    }
}

/// Judges one new picture against its golden picture.
pub fn judge(cfg: &GoldenConfig, name: &str, golden: &Picture, new: &Picture) -> Outcome {
    let (region, green_min) = cfg.ground_for(name);
    let ground_green = picture::green_share(new, region, cfg.sample_step);
    let mut out = Outcome { name: name.to_string(), changed_fraction: 0.0, max_delta: 0, ground_green, problems: vec![] };
    match picture::diff(golden, new, cfg.pixel_tolerance) {
        Err(e) => out.problems.push(e),
        Ok(d) => {
            out.max_delta = d.max_delta;
            out.changed_fraction = d.fraction();
            if out.changed_fraction > cfg.max_changed_fraction {
                out.problems.push(format!(
                    "{:.2}% of pixels changed (limit {:.2}%)",
                    out.changed_fraction * 100.0,
                    cfg.max_changed_fraction * 100.0
                ));
            }
        }
    }
    if ground_green < green_min {
        out.problems.push(format!(
            "ground not green enough ({:.0}% green, need {:.0}%)",
            ground_green * 100.0,
            green_min * 100.0
        ));
    }
    out
}

/// Runs the check for every picture listed in the config. Returns the exit code.
pub fn run_cli(raw: &[String]) -> i32 {
    let golden_dir = value_of(raw, "--golden")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| paths::repo_path("tests/golden"));
    let Some(new_dir) = value_of(raw, "--new").map(std::path::PathBuf::from) else {
        eprintln!("GOLDEN: FAIL (give --new=<folder with the new pictures>)");
        return 2;
    };
    let cfg = match load_config() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("GOLDEN: FAIL ({e})");
            return 2;
        }
    };
    let mut failed = 0;
    for name in &cfg.pictures {
        let file = format!("{name}.png");
        let loaded = picture::load(&golden_dir.join(&file)).and_then(|g| Ok((g, picture::load(&new_dir.join(&file))?)));
        let outcome = match loaded {
            Ok((g, n)) => judge(&cfg, name, &g, &n),
            Err(e) => Outcome { name: name.clone(), changed_fraction: 0.0, max_delta: 0, ground_green: 0.0, problems: vec![e] },
        };
        if outcome.passed() {
            println!(
                "PICTURE {}: PASS (changed {:.3}%, max step {}, ground green {:.0}%)",
                name,
                outcome.changed_fraction * 100.0,
                outcome.max_delta,
                outcome.ground_green * 100.0
            );
        } else {
            failed += 1;
            println!("PICTURE {}: FAIL", name);
            for p in &outcome.problems {
                println!("  {p}");
            }
        }
    }
    if failed == 0 {
        println!("GOLDEN: PASS ({} pictures)", cfg.pictures.len());
        0
    } else {
        println!("GOLDEN: FAIL ({failed} of {} pictures)", cfg.pictures.len());
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> GoldenConfig {
        GoldenConfig {
            pictures: vec!["a".into()],
            pixel_tolerance: 4,
            max_changed_fraction: 0.01,
            ground_region: [0.0, 0.5, 1.0, 1.0],
            ground_green_min: 0.6,
            sample_step: 1,
            overrides: BTreeMap::new(),
        }
    }

    fn fill(rgb: [u8; 3]) -> Picture {
        let rgba = (0..100).flat_map(|_| [rgb[0], rgb[1], rgb[2], 255]).collect();
        Picture::new(10, 10, rgba).expect("sized")
    }

    #[test]
    fn same_green_picture_passes() {
        let g = fill([90, 160, 60]);
        let out = judge(&cfg(), "a", &g, &g.clone());
        assert!(out.passed(), "{:?}", out.problems);
        assert_eq!(out.changed_fraction, 0.0);
    }

    #[test]
    fn purple_ground_fails_even_when_it_matches_itself() {
        let g = fill([150, 60, 170]);
        let out = judge(&cfg(), "a", &g, &g.clone());
        assert!(!out.passed());
        assert!(out.problems.iter().any(|p| p.contains("not green")));
    }

    #[test]
    fn many_changed_pixels_fail() {
        let g = fill([90, 160, 60]);
        let mut n = g.clone();
        for i in 0..20 {
            n.rgba[i * 4] = 255;
        }
        let out = judge(&cfg(), "a", &g, &n);
        assert!(out.problems.iter().any(|p| p.contains("pixels changed")));
    }

    #[test]
    fn an_override_changes_only_its_picture() {
        let mut c = cfg();
        c.overrides.insert("a".into(), GroundOverride { ground_region: None, ground_green_min: Some(0.0) });
        assert_eq!(c.ground_for("a").1, 0.0);
        assert_eq!(c.ground_for("b").1, 0.6);
        assert_eq!(c.ground_for("a").0, Region([0.0, 0.5, 1.0, 1.0]));
        let purple = fill([150, 60, 170]);
        assert!(judge(&c, "a", &purple, &purple.clone()).passed(), "night-style override skips the green test");
    }

    #[test]
    fn the_config_file_parses() {
        let cfg = load_config().expect("data/golden_check.json must parse");
        // R76: the night camp picture joined the five (6 in all)
        assert_eq!(cfg.pictures.len(), 6);
        assert!(cfg.pictures.iter().any(|p| p == "night_camp"));
    }
}
