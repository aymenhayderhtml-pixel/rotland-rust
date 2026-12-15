//! New WARN or ERROR log lines since the player arrived at the stop.

use super::Ctx;

pub fn check(ctx: &Ctx) -> Vec<String> {
    crate::bug_snapshot::events::recent_now(ctx.since)
        .into_iter()
        .filter(|line| is_problem(line) && !super::models::is_missing_model(line))
        .take(5)
        .collect()
}

/// The log line format is `HH:MM:SS LEVEL target: text`, level padded to 5 characters.
pub fn is_problem(line: &str) -> bool {
    line.contains(" WARN ") || line.contains(" ERROR ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_warn_and_error_lines_count() {
        assert!(is_problem("12:00:01 WARN  rotland: bad"));
        assert!(is_problem("12:00:01 ERROR rotland: bad"));
        assert!(!is_problem("12:00:01 INFO  rotland: fine"));
    }
}
