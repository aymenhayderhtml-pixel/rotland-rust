//! Report text: one line per problem, `<stop> | <check> | <detail>`.

/// The first line of the report: how many stops, and what the sweep does not check yet.
pub fn header(stops: usize) -> String {
    format!(
        "sweep: {stops} stops. Not checked: props placement, model fallbacks, stand spot in solids, inside worlds (not visited)."
    )
}

pub fn problem_line(stop: &str, check: &str, detail: &str) -> String {
    format!("{stop} | {check} | {detail}")
}

pub fn count_line(problems: usize) -> String {
    format!("problems: {problems}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn problem_line_has_three_parts() {
        assert_eq!(problem_line("town Halden", "fps", "avg 12"), "town Halden | fps | avg 12");
    }

    #[test]
    fn count_line_counts() {
        assert_eq!(count_line(0), "problems: 0");
        assert_eq!(count_line(3), "problems: 3");
    }
}
