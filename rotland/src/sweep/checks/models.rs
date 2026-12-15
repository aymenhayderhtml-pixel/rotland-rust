//! A prop model that is not in the pack shows as a missing box: the game logs `is not in the pack`.

use super::Ctx;

const MISSING: &str = "is not in the pack";

pub fn check(ctx: &Ctx) -> Vec<String> {
    crate::bug_snapshot::events::recent_now(ctx.since)
        .into_iter()
        .filter(|line| is_missing_model(line))
        .take(5)
        .map(|line| format!("model missing: {line}"))
        .collect()
}

pub fn is_missing_model(line: &str) -> bool {
    line.contains(MISSING)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spots_the_missing_model_line() {
        assert!(is_missing_model("12:00:01 WARN  rotland::props: model oak_big is not in the pack"));
        assert!(!is_missing_model("12:00:01 WARN  rotland: bad"));
    }
}
