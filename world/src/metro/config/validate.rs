//! Consistency checks for `data/metro.json` before the city is built.

use crate::metro::layout::Reserved;

use super::types::MetroConfig;

impl MetroConfig {
    /// Checks every field that the layout code relies on.
    pub fn validate(&self) -> Result<(), String> {
        let positive = [
            self.center_distance,
            self.block_size,
            self.street_width,
            self.avenue_width,
            self.towers.floor_height,
            self.towers.lot_gap,
            self.highway.highway_width,
            self.jam.jam_length,
            self.skyline.skyline_distance,
        ];
        if positive.iter().any(|v| *v <= 0.0) {
            return Err("metro.json: distances, widths and heights must be positive".into());
        }
        if self.size_blocks <= 0 || self.avenue_every <= 0 || self.skirt_width < 0.0 {
            return Err("metro.json: sizeBlocks, avenueEvery must be positive; skirtWidth >= 0".into());
        }
        if !(0.0..=1.0).contains(&self.corner_drop_chance) {
            return Err("metro.json: cornerDropChance must be within 0..1".into());
        }
        self.validate_districts()?;
        self.validate_reserved()?;
        for (name, t) in [
            ("edge", &self.towers.edge),
            ("midtown", &self.towers.midtown),
            ("core", &self.towers.core),
        ] {
            if t.floors[0] > t.floors[1] || t.footprint[0] > t.footprint[1] || t.footprint[0] <= 0.0 {
                return Err(format!("metro.json: towers.{name} ranges are reversed or empty"));
            }
        }
        if self.towers.landmark_count[0] > self.towers.landmark_count[1]
            || self.towers.landmark_floors[0] > self.towers.landmark_floors[1]
            || self.towers.max_lots_per_block == 0
        {
            return Err("metro.json: towers landmark or lot ranges are invalid".into());
        }
        if self.highway.lanes == 0 || self.jam.car_models.is_empty() {
            return Err("metro.json: highway needs lanes and jam needs car models".into());
        }
        Ok(())
    }

    fn validate_districts(&self) -> Result<(), String> {
        let d = &self.districts;
        if d.edge_rings < 0 || d.midtown_rings < 0 || d.core_blocks <= 0 {
            return Err("metro.json: district ring sizes must be >= 0 (core >= 1)".into());
        }
        let total = d.core_blocks + 2 * d.midtown_rings + 2 * d.edge_rings;
        if total != self.size_blocks {
            return Err(format!(
                "metro.json: districts add up to {total} blocks but sizeBlocks is {}",
                self.size_blocks
            ));
        }
        Ok(())
    }

    fn validate_reserved(&self) -> Result<(), String> {
        let n = self.size_blocks;
        let mut occupied = vec![false; (n * n) as usize];
        for kind in Reserved::ALL {
            if !self.reserved.iter().any(|a| a.kind == kind) {
                return Err(format!("metro.json: reserved kind {kind:?} is missing"));
            }
        }
        for area in &self.reserved {
            let inside = area.w >= 1
                && area.h >= 1
                && area.ix >= 0
                && area.iz >= 0
                && area.ix + area.w <= n
                && area.iz + area.h <= n;
            if !inside {
                return Err(format!("metro.json: reserved {:?} is outside the grid", area.kind));
            }
            for z in area.iz..area.iz + area.h {
                for x in area.ix..area.ix + area.w {
                    let cell = &mut occupied[(z * n + x) as usize];
                    if *cell {
                        return Err(format!("metro.json: reserved {:?} overlaps another area", area.kind));
                    }
                    *cell = true;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;
    use crate::metro::layout::Reserved;

    fn load() -> MetroConfig {
        let path = paths::repo_path("data/metro.json");
        MetroConfig::load_from_file(path).expect("data/metro.json must load")
    }

    #[test]
    fn loads_every_top_level_key_and_all_reserved_kinds() {
        let cfg = load();
        assert_eq!(cfg.key, "new_halden");
        assert_eq!(cfg.name, "New Halden");
        assert_eq!(cfg.size_blocks, 32);
        assert_eq!(cfg.block_size, 64.0);
        assert_eq!(cfg.districts.core_blocks, 10);
        assert_eq!(cfg.reserved.len(), 8);
        for kind in Reserved::ALL {
            assert!(cfg.reserved.iter().any(|a| a.kind == kind), "missing {kind:?}");
        }
        assert_eq!(cfg.reference_dir, Vec2::X, "reference_dir is runtime-only");
    }

    #[test]
    fn rejects_district_sum_mismatch() {
        let mut cfg = load();
        cfg.districts.core_blocks += 1;
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn rejects_overlapping_reserved_areas() {
        let mut cfg = load();
        cfg.reserved[1].ix = cfg.reserved[0].ix;
        cfg.reserved[1].iz = cfg.reserved[0].iz;
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn rejects_missing_reserved_kind() {
        let mut cfg = load();
        cfg.reserved.remove(0);
        assert!(cfg.validate().is_err());
    }
}
