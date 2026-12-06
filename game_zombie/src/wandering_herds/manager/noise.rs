use super::*;

impl MegaHerdManager {
    /// Feeds frame noises (shots, cars, boats, screams) and the R79 noise heat map to lure nearby herds.
    /// Noises inside the camp exclusion radius never pull a herd into the camp safe zone.
    pub fn apply_noises(&mut self, noises: &[(Vec3, f32)], noise_grid: Option<&Grid>) {
        let mut heat_peak: Option<(Vec2, f32)> = None;
        if let Some(grid) = noise_grid {
            let n = grid.cells_per_side();
            for iz in 0..n {
                for ix in 0..n {
                    let v = grid.value(ix, iz);
                    if v >= self.cfg.noise_min_heat
                        && heat_peak.is_none_or(|(_, best)| v > best)
                    {
                        heat_peak = Some((grid.cell_centre(ix, iz), v));
                    }
                }
            }
        }

        let camp_center = self.camp_center;
        let camp_excl = self.camp_excl_radius_m;
        let min_radius = self.cfg.noise_min_radius_m;
        let hear_mult = self.cfg.noise_hear_multiplier;
        let max_lure_dist = self.cfg.noise_max_lure_dist_m;
        let lure_duration = self.cfg.noise_lure_duration_s;

        for herd in &mut self.herds {
            if herd.total_size() == 0 {
                continue;
            }
            let mut best_target: Option<(Vec2, f32)> = None;
            for &(pos3, radius) in noises {
                if radius < min_radius {
                    continue;
                }
                let src = Vec2::new(pos3.x, pos3.z);
                if camp_center.is_some_and(|c| src.distance(c) < camp_excl) {
                    continue;
                }
                let hear_dist = (radius * hear_mult).min(max_lure_dist);
                let dist = herd.position.distance(src);
                if dist <= hear_dist && best_target.is_none_or(|(_, bd)| dist < bd) {
                    best_target = Some((src, dist));
                }
            }
            if best_target.is_none()
                && let Some((src, _heat)) = heat_peak
                && !camp_center.is_some_and(|c| src.distance(c) < camp_excl)
            {
                let dist = herd.position.distance(src);
                if dist <= max_lure_dist {
                    best_target = Some((src, dist));
                }
            }
            if let Some((target, _)) = best_target {
                herd.lure_target = Some(target);
                herd.lure_timer = lure_duration;
            }
        }
    }

    /// Returns living mega-herds within `warningRadiusM` of `player`, sorted nearest first.
    pub fn nearby_warnings(&self, player: Vec2) -> Vec<MegaHerdWarning> {
        let r2 = self.cfg.warning_radius_m * self.cfg.warning_radius_m;
        let mut out: Vec<MegaHerdWarning> = self
            .herds
            .iter()
            .filter(|h| h.total_size() > 0 && h.position.distance_squared(player) <= r2)
            .map(|h| MegaHerdWarning {
                herd_id: h.id,
                position: h.position,
                size: h.total_size(),
            })
            .collect();
        out.sort_by(|a, b| {
            a.position
                .distance_squared(player)
                .total_cmp(&b.position.distance_squared(player))
        });
        out
    }
}
