//! `--crash-test` (R70-06): forces one panic on the first sim frame, to test the crash folder.
//! It does nothing unless `--save-dir` is also given, so it can never touch the real save folder.
use engine::EngineArgs;

/// True when `--crash-test` is given together with `--save-dir=<folder>`.
pub fn crash_test_requested(args: &EngineArgs) -> bool {
    if !args.flag("--crash-test") {
        return false;
    }
    if args.value("--save-dir").is_none() {
        log::warn!("--crash-test ignored: give --save-dir=<scratch folder> too");
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(extra: &[&str]) -> EngineArgs {
        let mut all = vec!["rotland".to_string()];
        all.extend(extra.iter().map(|s| s.to_string()));
        EngineArgs::parse(all)
    }

    #[test]
    fn crash_flag_on_when_flag_present() {
        assert!(crash_test_requested(&parse(&["--crash-test", "--save-dir=/tmp/x"])));
    }

    #[test]
    fn crash_flag_does_not_fire_without_flag() {
        assert!(!crash_test_requested(&parse(&["--save-dir=/tmp/x"])));
        assert!(!crash_test_requested(&parse(&[])));
    }

    #[test]
    fn crash_flag_needs_save_dir() {
        assert!(!crash_test_requested(&parse(&["--crash-test"])));
    }
}
