use crate::stadium_horde::{
    HordePhase, StadiumHordeConfig, gate_for_member, may_despawn, phase_at, split_counts,
    wants_real,
};

fn cfg() -> StadiumHordeConfig {
    StadiumHordeConfig::from_repo().expect("data/stadium_horde.json should load")
}

fn json_with(edit: impl FnOnce(&mut serde_json::Value)) -> String {
    let mut value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(paths::repo_path("data/stadium_horde.json")).unwrap())
            .unwrap();
    edit(&mut value);
    value.to_string()
}

#[test]
fn noon_is_all_inside() {
    let c = cfg();
    assert_eq!(split_counts(12.0, &c).inside, c.total);
    assert_eq!(split_counts(12.0, &c).outside, 0);
    assert_eq!(phase_at(12.0, &c), HordePhase::Inside);
}

#[test]
fn late_night_is_all_outside() {
    let c = cfg();
    for hour in [23.0, 2.0, 0.0] {
        assert_eq!(phase_at(hour, &c), HordePhase::Outside, "hour {hour}");
        assert_eq!(split_counts(hour, &c).outside, c.total, "hour {hour}");
        assert_eq!(split_counts(hour, &c).inside, 0, "hour {hour}");
    }
}

#[test]
fn dawn_is_returning_and_evening_is_leaving() {
    let c = cfg();
    assert_eq!(phase_at(6.0, &c), HordePhase::Returning);
    let dawn = split_counts(6.0, &c).inside;
    assert!(dawn > 0 && dawn < c.total);
    assert_eq!(phase_at(21.0, &c), HordePhase::Leaving);
    let dusk = split_counts(21.0, &c).outside;
    assert!(dusk > 0 && dusk < c.total);
}

#[test]
fn inside_plus_outside_is_total_every_quarter_hour() {
    let c = cfg();
    let mut hour = 0.0_f32;
    while hour < 24.0 {
        let s = split_counts(hour, &c);
        assert_eq!(s.inside + s.outside, c.total, "hour {hour}");
        hour += 0.25;
    }
}

#[test]
fn hours_wrap_past_midnight() {
    let c = cfg();
    assert_eq!(phase_at(-1.0, &c), phase_at(23.0, &c));
    assert_eq!(phase_at(24.0, &c), phase_at(0.0, &c));
    assert_eq!(split_counts(25.0, &c), split_counts(1.0, &c));
}

#[test]
fn leaving_outside_count_never_drops() {
    let c = cfg();
    let mut last = 0;
    let mut hour = 20.0_f32;
    while hour < 22.0 {
        let out = split_counts(hour, &c).outside;
        assert!(out >= last, "hour {hour}: {out} < {last}");
        last = out;
        hour += 0.1;
    }
}

#[test]
fn returning_inside_count_never_drops() {
    let c = cfg();
    let mut last = 0;
    let mut hour = 5.0_f32;
    while hour < 7.0 {
        let inside = split_counts(hour, &c).inside;
        assert!(inside >= last, "hour {hour}: {inside} < {last}");
        last = inside;
        hour += 0.1;
    }
}

#[test]
fn gates_are_dealt_in_turn() {
    let got: Vec<usize> = (0..5).map(|m| gate_for_member(m, 4)).collect();
    assert_eq!(got, vec![0, 1, 2, 3, 0]);
    assert_eq!(gate_for_member(7, 0), 0);
}

#[test]
fn real_zombies_only_near_the_player() {
    let c = cfg();
    assert!(wants_real(119.9, &c));
    assert!(wants_real(120.0, &c));
    assert!(!wants_real(120.1, &c));
}

#[test]
fn chasing_zombies_never_despawn() {
    let c = cfg();
    assert!(!may_despawn(500.0, true, &c));
    assert!(may_despawn(151.0, false, &c));
    assert!(!may_despawn(149.0, false, &c));
}

#[test]
fn loader_rejects_bad_numbers() {
    let zero_total = json_with(|v| v["total"] = 0.into());
    assert!(StadiumHordeConfig::from_json(&zero_total).is_err());

    let late_inside = json_with(|v| v["insideHour"] = 21.0.into());
    assert!(StadiumHordeConfig::from_json(&late_inside).is_err());

    let hour_24 = json_with(|v| v["outsideHour"] = 24.0.into());
    assert!(StadiumHordeConfig::from_json(&hour_24).is_err());
}
