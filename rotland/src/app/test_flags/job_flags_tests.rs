//! Unit tests for the R60-05 job board flags: tab names, the names string and the defaults.

use engine::EngineArgs;

use super::job_flags::{parse_job_tab, JobTabFlag, JOB_TAB_FLAG_NAMES};
use super::TestFlags;

fn make_args(raw: &[&str]) -> EngineArgs {
    EngineArgs::parse(raw.iter().map(|s| (*s).to_string()).collect())
}

#[test]
fn job_flag_parses_three_tabs() {
    assert_eq!(parse_job_tab("quick"), Some(JobTabFlag::Quick));
    assert_eq!(parse_job_tab("FIELD"), Some(JobTabFlag::Field));
    assert_eq!(parse_job_tab(" Radio "), Some(JobTabFlag::Radio));
}

#[test]
fn job_flag_unknown_tab_is_none() {
    assert_eq!(parse_job_tab("bounties"), None);
    assert_eq!(parse_job_tab("guild"), None);
    assert_eq!(parse_job_tab(""), None);
}

#[test]
fn job_flag_names_string_lists_all_three() {
    assert!(JOB_TAB_FLAG_NAMES.contains("quick"));
    assert!(JOB_TAB_FLAG_NAMES.contains("field"));
    assert!(JOB_TAB_FLAG_NAMES.contains("radio"));
}

#[test]
fn job_flag_default_is_none_and_false() {
    let flags = TestFlags::from_args(&make_args(&[]));
    assert_eq!(flags.job_tab, None);
    assert!(!flags.job_demo);
}

#[test]
fn job_flag_from_args_reads_tab_and_demo() {
    let flags = TestFlags::from_args(&make_args(&["--job-tab=radio", "--job-demo"]));
    assert_eq!(flags.job_tab, Some(JobTabFlag::Radio));
    assert!(flags.job_demo);
    let bad = TestFlags::from_args(&make_args(&["--job-tab=nope"]));
    assert_eq!(bad.job_tab, None);
}
