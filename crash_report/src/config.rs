use serde::Deserialize;

/// Settings read from `data/crash.json`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrashConfig {
    pub log_lines: usize,
}

impl CrashConfig {
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crash_config_reads_log_lines() {
        let config = CrashConfig::from_json(include_str!("../../data/crash.json")).unwrap();
        assert_eq!(config.log_lines, 100);
    }
}
