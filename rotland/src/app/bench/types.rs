use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BenchStepResult {
    pub step: usize,
    pub copies: usize,
    pub triangles: u64,
    pub shadow_triangles: u64,
    pub draw_calls: u64,
    pub median_frame_ms: f64,
    pub p95_frame_ms: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BenchOutput {
    pub steps: Vec<BenchStepResult>,
    pub triangles_at_60: u64,
    pub triangles_at_30: u64,
    pub extrapolated: bool,
}
