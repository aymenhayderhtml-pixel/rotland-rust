//! The stops of the walk: every territory centre in `data/region.json`, then every outer town.

use world::WorldGenerator;

#[derive(Debug, Clone)]
pub struct Stop {
    pub name: String,
    pub x: f32,
    pub z: f32,
}

pub fn build(wgen: &WorldGenerator) -> Vec<Stop> {
    let text = std::fs::read_to_string(paths::repo_path("data/region.json")).unwrap_or_default();
    let mut out = territory_stops(&text);
    for town in wgen.towns() {
        out.push(Stop { name: format!("town {}", town.name), x: town.center.x, z: town.center.y });
    }
    out
}

/// Pure: the territory centres from the text of `data/region.json`.
pub fn territory_stops(text: &str) -> Vec<Stop> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else { return Vec::new() };
    let mut out = Vec::new();
    for t in v["territories"].as_array().into_iter().flatten() {
        let (Some(id), Some(c)) = (t["id"].as_str(), t["center"].as_array()) else { continue };
        let x = c.first().and_then(|n| n.as_f64());
        let z = c.get(1).and_then(|n| n.as_f64());
        if let (Some(x), Some(z)) = (x, z) {
            out.push(Stop { name: format!("territory {id}"), x: x as f32, z: z as f32 });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_territory_centres() {
        let text = r#"{"territories": [{"id": "camp", "center": [0, 0]}, {"id": "halden", "center": [900, 900.5]}, {"id": "bad"}]}"#;
        let stops = territory_stops(text);
        assert_eq!(stops.len(), 2);
        assert_eq!(stops[1].name, "territory halden");
        assert_eq!(stops[1].z, 900.5);
    }
}
