//! Scene steps (V3.1 T3-BOT): timed actions a scene file runs inside the game, and the `PASS` / `FAIL`
//! lines their `expect` steps write. Pure: the game asks `StepRunner::due` each frame and carries out
//! each action it gets back; this file only parses, orders and judges.
//!
//! Scene JSON: `"steps": [ {"atFrame": 10, "do": "teleport", "near": "mf_01"}, ... ]`.
//! Actions: teleport (x,z or near), press (key), hold (key, seconds), wait (frames; a marker only,
//! later steps keep their own atFrame), expect (what, value), grant (what, value; test only), save, load, skipday.

use std::io::Write;
use std::path::Path;

use serde::Deserialize;
use serde_json::Value;

/// One step: the frame it runs on, and what it does.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct StepDef {
    #[serde(rename = "atFrame")]
    pub at_frame: u64,
    #[serde(flatten)]
    pub action: Action,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(tag = "do", rename_all = "lowercase")]
pub enum Action {
    /// Stand at `x`,`z` (metres), or beside the named place (a fragment id or hollow spot).
    Teleport {
        #[serde(default)]
        x: Option<f32>,
        #[serde(default)]
        z: Option<f32>,
        #[serde(default)]
        near: Option<String>,
    },
    /// Press a key once (`E`, `F7`, `sleep`, ...).
    Press { key: String },
    /// Hold a key for `seconds`.
    Hold { key: String, seconds: f32 },
    /// Marker only: nothing happens. Timing comes from each step's `atFrame`.
    Wait { frames: u64 },
    /// Check one value now. Prints PASS or FAIL.
    Expect { what: String, value: Value },
    /// Test only: give a value the game does not reach by play (`fragments`).
    Grant { what: String, value: Value },
    Save,
    Load,
    /// Test only: the clock runs on to the next morning (06:00), like a night's sleep.
    Skipday,
}

/// What an `expect` step can check.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Want {
    /// Mystery fragments found (at least `value`).
    Fragments,
    /// Region day number (at least `value`).
    RegionDay,
    /// The player has this item id (`value` is the id).
    HasItem,
    /// The inside world the player stands in (`value` is its id; `""` for none).
    InsideWorld,
    /// The Hollow door is open (`value` is `hollow`; `""` when still sealed).
    HollowOpen,
    /// Player health is above `value`.
    HpAbove,
}

impl Want {
    pub fn parse(what: &str) -> Option<Self> {
        Some(match what {
            "fragments" => Self::Fragments,
            "region_day" => Self::RegionDay,
            "has_item" => Self::HasItem,
            "inside_world" => Self::InsideWorld,
            "hollow_open" => Self::HollowOpen,
            "hp_above" => Self::HpAbove,
            _ => return None,
        })
    }

    /// The `grant` step can only add fragments for now.
    fn grantable(self) -> bool {
        self == Self::Fragments
    }
}

/// The steps in frame order, and the next one to run.
pub struct StepRunner {
    steps: Vec<StepDef>,
    next: usize,
}

impl StepRunner {
    pub fn new(steps: &[StepDef]) -> Self {
        Self { steps: steps.to_vec(), next: 0 }
    }

    /// The actions whose frame has come, in order. Each comes back once.
    pub fn due(&mut self, frame: u64) -> Vec<Action> {
        let mut out = Vec::new();
        while let Some(step) = self.steps.get(self.next) {
            if step.at_frame > frame {
                break;
            }
            out.push(step.action.clone());
            self.next += 1;
        }
        out
    }

    /// True once every step has been handed out.
    #[cfg(test)]
    pub fn done(&self) -> bool {
        self.next >= self.steps.len()
    }
}

/// Checks a scene's steps: frames in order, inside the run, known `expect` and `grant` values.
pub fn check(steps: &[StepDef], frames: Option<u64>) -> Result<(), String> {
    let mut last = 0;
    for step in steps {
        if step.at_frame < last {
            return Err(format!("step at frame {} is out of order", step.at_frame));
        }
        last = step.at_frame;
        if let Some(end) = frames
            && step.at_frame >= end
        {
            return Err(format!("step at frame {} is past the last frame {end}", step.at_frame));
        }
        match &step.action {
            Action::Expect { what, .. } if Want::parse(what).is_none() => {
                return Err(format!("unknown expect '{what}'"));
            }
            Action::Grant { what, .. } if !Want::parse(what).is_some_and(Want::grantable) => {
                return Err(format!("grant '{what}' is not supported"));
            }
            Action::Teleport { x, z, near } if near.is_none() && (x.is_none() || z.is_none()) => {
                return Err("teleport needs x and z, or near".to_string());
            }
            _ => {}
        }
    }
    Ok(())
}

/// Judges one `expect`: numbers are "at least" (hp is "above"), ids must match exactly.
/// Returns the line to print: `PASS <scene> <what>` or `FAIL <scene> <what> got=<x> want=<y>`.
pub fn judge(scene: &str, what: &str, want: &Value, got: &Value) -> String {
    let ok = match Want::parse(what) {
        Some(Want::Fragments | Want::RegionDay) => num(got) >= num(want),
        Some(Want::HpAbove) => num(got) > num(want),
        Some(Want::HasItem | Want::InsideWorld | Want::HollowOpen) => text(got) == text(want),
        None => false,
    };
    if ok {
        format!("PASS {scene} {what}")
    } else {
        format!("FAIL {scene} {what} got={} want={}", text(got), text(want))
    }
}

/// Writes one result line to stdout and appends it to `<out>/steps.txt` (read by tools/bot.sh).
pub fn emit(out_dir: &Path, line: &str) {
    println!("{line}");
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(out_dir.join("steps.txt")) {
        let _ = writeln!(file, "{line}");
    }
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn steps(text: &str) -> Vec<StepDef> {
        serde_json::from_str(text).expect("steps parse")
    }

    #[test]
    fn due_hands_out_each_step_once_in_order() {
        let list = steps(r#"[{"atFrame":2,"do":"press","key":"E"},{"atFrame":2,"do":"save"},{"atFrame":5,"do":"load"}]"#);
        let mut run = StepRunner::new(&list);
        assert!(run.due(1).is_empty());
        assert_eq!(run.due(2).len(), 2);
        assert!(run.due(3).is_empty());
        assert_eq!(run.due(9), vec![Action::Load]);
        assert!(run.done());
    }

    #[test]
    fn check_refuses_bad_steps() {
        assert!(check(&steps(r#"[{"atFrame":5,"do":"save"},{"atFrame":3,"do":"save"}]"#), Some(9)).is_err());
        assert!(check(&steps(r#"[{"atFrame":9,"do":"save"}]"#), Some(9)).is_err());
        assert!(check(&steps(r#"[{"atFrame":1,"do":"expect","what":"gold","value":1}]"#), Some(9)).is_err());
        assert!(check(&steps(r#"[{"atFrame":1,"do":"teleport","x":1}]"#), Some(9)).is_err());
        assert!(check(&steps(r#"[{"atFrame":1,"do":"teleport","near":"mf_01"}]"#), Some(9)).is_ok());
    }

    #[test]
    fn judge_prints_pass_or_fail() {
        assert_eq!(judge("s", "fragments", &json!(1), &json!(2)), "PASS s fragments");
        assert_eq!(judge("s", "fragments", &json!(1), &json!(0)), "FAIL s fragments got=0 want=1");
        assert_eq!(judge("s", "hp_above", &json!(0), &json!(0.0)), "FAIL s hp_above got=0.0 want=0");
        assert_eq!(judge("s", "inside_world", &json!("hollow"), &json!("hollow")), "PASS s inside_world");
    }
}
