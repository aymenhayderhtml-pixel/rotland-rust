//! Context-driven text lines (S8: Elan Ruskin GDC 2012 dynamic dialog rule matcher).

use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Typed fact value stored in a [`FactMap`] and compared by [`DialogCriterion`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FactValue {
    Bool(bool),
    Num(f32),
    Text(String),
}

/// Comparison operator for a rule criterion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CriterionOp {
    Eq,
    Ne,
    Lt,
    Lte,
    Gt,
    Gte,
}

/// Single fact predicate in a [`DialogRule`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DialogCriterion {
    pub key: String,
    pub op: CriterionOp,
    pub value: FactValue,
}

impl DialogCriterion {
    /// Returns true when `facts` satisfies this criterion.
    pub fn matches(&self, facts: &FactMap) -> bool {
        let Some(actual) = facts.get(&self.key) else {
            return false;
        };
        match (self.op, actual, &self.value) {
            (CriterionOp::Eq, FactValue::Bool(a), FactValue::Bool(b)) => a == b,
            (CriterionOp::Ne, FactValue::Bool(a), FactValue::Bool(b)) => a != b,
            (CriterionOp::Eq, FactValue::Text(a), FactValue::Text(b)) => a == b,
            (CriterionOp::Ne, FactValue::Text(a), FactValue::Text(b)) => a != b,
            (op, FactValue::Num(a), FactValue::Num(b)) => match op {
                CriterionOp::Eq => (a - b).abs() < 1e-4,
                CriterionOp::Ne => (a - b).abs() >= 1e-4,
                CriterionOp::Lt => a < b,
                CriterionOp::Lte => a <= b,
                CriterionOp::Gt => a > b,
                CriterionOp::Gte => a >= b,
            },
            _ => false,
        }
    }
}

/// One context dialog rule loaded from `data/companion_lines.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DialogRule {
    pub id: String,
    pub criteria: Vec<DialogCriterion>,
    pub responses: Vec<String>,
    #[serde(default)]
    pub priority: i32,
    #[serde(default = "default_rule_cooldown")]
    pub cooldown_s: f32,
}

fn default_rule_cooldown() -> f32 {
    12.0 // data: companion_lines.json cooldownS
}

/// Full set of context line rules loaded from `data/companion_lines.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CompanionLinesConfig {
    pub rules: Vec<DialogRule>,
}

impl CompanionLinesConfig {
    /// Loads `data/companion_lines.json` from `path`.
    pub fn load_from_file(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        serde_json::from_str(&raw)
            .map_err(|e| format!("failed to parse {}: {e}", path.display()))
    }

    /// Loads `data/companion_lines.json` via `paths::repo_path`.
    pub fn from_repo() -> Result<Self, String> {
        Self::load_from_file(&paths::repo_path("data/companion_lines.json"))
    }
}

/// Key-value fact table for one dialog query.
#[derive(Debug, Clone, Default)]
pub struct FactMap {
    facts: HashMap<String, FactValue>,
}

impl FactMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_text(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.facts.insert(key.into(), FactValue::Text(value.into()));
    }

    pub fn set_num(&mut self, key: impl Into<String>, value: f32) {
        self.facts.insert(key.into(), FactValue::Num(value));
    }

    pub fn set_bool(&mut self, key: impl Into<String>, value: bool) {
        self.facts.insert(key.into(), FactValue::Bool(value));
    }

    pub fn get(&self, key: &str) -> Option<&FactValue> {
        self.facts.get(key)
    }
}

/// Per-companion cooldown and response rotation state.
#[derive(Debug, Clone, Default)]
pub struct DialogSpeakerState {
    pub speaker_cooldown: f32,
    pub rule_cooldowns: HashMap<String, f32>,
    pub response_cursor: usize,
}

impl DialogSpeakerState {
    /// Advances speaker and per-rule cooldowns by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        self.speaker_cooldown = (self.speaker_cooldown - dt).max(0.0);
        for left in self.rule_cooldowns.values_mut() {
            *left = (*left - dt).max(0.0);
        }
        self.rule_cooldowns.retain(|_, left| *left > 0.0);
    }
}

/// Result of a matching context line query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchedLine {
    pub rule_id: String,
    pub text: String,
    pub score: i32,
}

/// Selects the highest-specificity matching rule that is off cooldown (Elan Ruskin rule scoring).
/// Specificity = `criteria.len() * 100 + rule.priority`.
pub fn select_best_line(
    cfg: &CompanionLinesConfig,
    facts: &FactMap,
    speaker: &mut DialogSpeakerState,
    speaker_cooldown_s: f32,
) -> Option<MatchedLine> {
    if speaker.speaker_cooldown > 0.0 {
        return None;
    }

    let mut best: Option<(&DialogRule, i32)> = None;
    for rule in &cfg.rules {
        if rule.responses.is_empty() {
            continue;
        }
        if speaker.rule_cooldowns.get(&rule.id).copied().unwrap_or(0.0) > 0.0 {
            continue;
        }
        if rule.criteria.iter().all(|c| c.matches(facts)) {
            let score = (rule.criteria.len() as i32) * 100 + rule.priority;
            if best.is_none_or(|(_, best_score)| score > best_score) {
                best = Some((rule, score));
            }
        }
    }

    let (rule, score) = best?;
    let idx = speaker.response_cursor % rule.responses.len();
    speaker.response_cursor = speaker.response_cursor.wrapping_add(1);
    speaker.speaker_cooldown = speaker_cooldown_s.max(0.0);
    if rule.cooldown_s > 0.0 {
        speaker.rule_cooldowns.insert(rule.id.clone(), rule.cooldown_s);
    }
    Some(MatchedLine {
        rule_id: rule.id.clone(),
        text: rule.responses[idx].clone(),
        score,
    })
}
