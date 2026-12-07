use super::super::plan_damage_props;
use super::*;


#[test]
fn damage_props_in_chunk_union_has_no_duplicates_and_uses_height() {
    let (_, dcfg, world) = setup_world();
    let slope = |x: f32, z: f32| 10.0 + 0.1 * x - 0.05 * z;
    let props = all_props(&world, &dcfg, &slope);
    let expected = plan_damage_props(&world, &dcfg);
    assert_eq!(props.len(), expected.len(), "union over chunks must match plan count");
    for exp in &expected {
        let hits = props
            .iter()
            .filter(|p| {
                p.model == exp.model
                    && (p.position.x - exp.pos.x).abs() < 1e-4
                    && (p.position.z - exp.pos.y).abs() < 1e-4
                    && (p.position.y - slope(exp.pos.x, exp.pos.y) - exp.y).abs() < 1e-3
            })
            .count();
        assert_eq!(hits, 1, "{} must appear once across all chunks", exp.model);
    }
    for p in &props {
        if p.model != "burnt_floor_overlay" {
            assert!((p.position.y - slope(p.position.x, p.position.z)).abs() < 1e-4);
            assert_eq!(p.scale, 1.0);
        }
    }
}

#[test]
fn damage_config_parses_and_rejects_reversed_range() {
    let json = std::fs::read_to_string(paths::repo_path("data/metro.json")).expect("read metro.json");
    assert!(load_damage(&json).is_ok());

    let custom = r#"{ "damage": { "fallenLengthM": [60, 80], "fallenWidthM": 24, "burntCarCount": [3, 5] } }"#;
    let parsed = load_damage(custom).expect("valid damage json");
    assert_eq!(parsed.fallen_length_m, [60.0, 80.0]);

    let bad_len = r#"{ "damage": { "fallenLengthM": [80, 60] } }"#;
    assert!(load_damage(bad_len).is_err(), "min > max fallenLengthM must fail");

    let bad_cars = r#"{ "damage": { "burntCarCount": [5, 3] } }"#;
    assert!(load_damage(bad_cars).is_err(), "min > max burntCarCount must fail");
}
