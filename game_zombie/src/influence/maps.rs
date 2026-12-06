//! The influence maps together (R79 S3): scent (the player's trail), noise (sounds), kill zones (where
//! zombies died) and the camp wall sectors. Feed events in (`on_player`, `on_noise`, `on_kill`,
//! `on_breach`), call `update` once per frame (decay runs on its own timer) and read `hunt_goal`.

use glam::{Vec2, Vec3};

use super::config::InfluenceConfig;
use super::grid::Grid;
use super::sectors::CampSectors;

/// Which map to look at (the F1 view shows each in its own colour).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InfluenceKind {
    Scent,
    Noise,
    KillZone,
}

pub struct InfluenceMaps {
    cfg: InfluenceConfig,
    scent: Grid,
    noise: Grid,
    kills: Grid,
    sectors: CampSectors,
    /// Where the last scent drop was (ground plane), so drops are spaced along the path.
    last_drop: Option<Vec2>,
    /// Seconds since the last decay step.
    pending: f32,
}

fn flat(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

impl InfluenceMaps {
    /// Empty maps, the windows centred on `centre` (the player).
    pub fn new(cfg: InfluenceConfig, centre: Vec3) -> Self {
        let c = flat(centre);
        let g = &cfg.grid;
        let sectors = CampSectors::new(cfg.camp_sectors.count);
        Self {
            scent: Grid::new(c, g.half_size_metres, g.cell_metres),
            noise: Grid::new(c, g.half_size_metres, g.cell_metres),
            kills: Grid::new(c, g.half_size_metres, g.cell_metres),
            sectors,
            last_drop: None,
            pending: 0.0,
            cfg,
        }
    }

    pub fn config(&self) -> &InfluenceConfig {
        &self.cfg
    }

    pub fn grid(&self, kind: InfluenceKind) -> &Grid {
        match kind {
            InfluenceKind::Scent => &self.scent,
            InfluenceKind::Noise => &self.noise,
            InfluenceKind::KillZone => &self.kills,
        }
    }

    pub fn sectors(&self) -> &CampSectors {
        &self.sectors
    }

    /// Mutable access to camp wall sectors so callers can feed wall health and guard defence.
    pub fn sectors_mut(&mut self) -> &mut CampSectors {
        &mut self.sectors
    }

    /// The player is at `pos`: leave a scent drop each `drop_every_metres` walked.
    pub fn on_player(&mut self, pos: Vec3) {
        let p = flat(pos);
        let due = self
            .last_drop
            .is_none_or(|last| last.distance(p) >= self.cfg.scent.drop_every_metres);
        if due {
            self.scent.add_cone(p, self.cfg.scent.radius_metres, self.cfg.scent.amount);
            self.last_drop = Some(p);
        }
    }

    /// A sound of `radius` metres was made at `pos` (gunshot, car, scream). Louder (bigger radius) is
    /// a stronger noise, up to `max_amount`.
    pub fn on_noise(&mut self, pos: Vec3, radius: f32) {
        let n = &self.cfg.noise;
        let amount = (radius * n.amount_per_radius_metre).min(n.max_amount);
        self.noise.add_cone(flat(pos), radius, amount);
    }

    /// A zombie died at `pos`: the spot becomes a kill zone.
    pub fn on_kill(&mut self, pos: Vec3) {
        let k = &self.cfg.kill_zone;
        self.kills.add_cone(flat(pos), k.radius_metres, k.amount);
    }

    /// A zombie stands at `offset` from the camp centre (x, z) for `dt` seconds, within the wall band.
    pub fn on_breach(&mut self, offset: Vec2, dt: f32) {
        let idx = self.sectors.sector_of(offset.x, offset.y);
        self.sectors.add_breach(idx, self.cfg.camp_sectors.breach_per_second * dt);
    }

    /// Per-frame step: every `update_seconds` decays all maps and moves the windows to follow `player`
    /// (None, e.g. in a safe zone, keeps the windows where they are).
    pub fn update(&mut self, dt: f32, player: Option<Vec3>) {
        self.pending += dt.max(0.0);
        if self.pending < self.cfg.update_seconds {
            return;
        }
        let secs = self.pending;
        self.pending = 0.0;
        if let Some(p) = player.map(flat) {
            self.scent.follow(p);
            self.noise.follow(p);
            self.kills.follow(p);
        }
        self.scent.scale((-self.cfg.scent.decay_per_second * secs).exp());
        self.noise.scale((-self.cfg.noise.decay_per_second * secs).exp());
        self.kills.scale((-self.cfg.kill_zone.decay_per_second * secs).exp());
        self.sectors.scale((-self.cfg.camp_sectors.decay_per_second * secs).exp());
    }

    /// Where a zombie at `pos` should walk to hunt: up the scent and noise, away from kill zones. None when
    /// the zombie smells or hears nothing (below `min_strength`) or the pulls cancel out.
    pub fn hunt_goal(&self, pos: Vec3) -> Option<Vec3> {
        let p = flat(pos);
        let strength = self.scent.sample(p) + self.noise.sample(p);
        if strength < self.cfg.hunt.min_strength {
            return None;
        }
        let pull = self.scent.gradient(p)
            + self.noise.gradient(p)
            - self.kills.gradient(p) * self.cfg.kill_zone.avoid_weight;
        if pull.length_squared() < 1e-8 {
            return None;
        }
        let dir = pull.normalize() * self.cfg.hunt.goal_metres;
        Some(Vec3::new(pos.x + dir.x, pos.y, pos.z + dir.y))
    }

    /// The camp wall sector with the most breach pressure left, if any.
    pub fn weakest_camp_sector(&self) -> Option<usize> {
        self.sectors.weakest()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> InfluenceConfig {
        InfluenceConfig::load_default().expect("data/influence.json")
    }

    fn at(x: f32, z: f32) -> Vec3 {
        Vec3::new(x, 0.0, z)
    }

    #[test]
    fn nothing_smelled_or_heard_means_no_hunt() {
        let maps = InfluenceMaps::new(cfg(), Vec3::ZERO);
        assert_eq!(maps.hunt_goal(at(0.0, 0.0)), None);
    }

    #[test]
    fn scent_is_dropped_only_after_walking_far_enough() {
        let mut maps = InfluenceMaps::new(cfg(), Vec3::ZERO);
        maps.on_player(at(0.0, 0.0));
        let one = maps.grid(InfluenceKind::Scent).max_value();
        maps.on_player(at(1.0, 0.0));
        assert!((maps.grid(InfluenceKind::Scent).max_value() - one).abs() < 1e-6);
        maps.on_player(at(3.5, 0.0));
        assert!(maps.grid(InfluenceKind::Scent).max_value() > one * 1.5);
    }

    #[test]
    fn a_noise_draws_the_hunt_toward_it() {
        let mut maps = InfluenceMaps::new(cfg(), Vec3::ZERO);
        // cell centres (2, 2) and (22, 2): the pull is exactly along +x
        maps.on_noise(at(22.0, 2.0), 30.0);
        let goal = maps.hunt_goal(at(2.0, 2.0)).expect("hears the noise");
        assert!((goal.z - 2.0).abs() < 1e-3, "goal {goal:?}");
        assert!((goal.x - (2.0 + cfg().hunt.goal_metres)).abs() < 1e-3, "goal {goal:?}");
    }

    #[test]
    fn a_kill_zone_pulls_the_hunt_back() {
        let mut without = InfluenceMaps::new(cfg(), Vec3::ZERO);
        without.on_noise(at(20.0, 0.0), 30.0);
        let mut with = InfluenceMaps::new(cfg(), Vec3::ZERO);
        with.on_noise(at(20.0, 0.0), 30.0);
        with.on_kill(at(2.0, 0.0));
        let a = without.hunt_goal(at(0.0, 0.0)).unwrap();
        let b = with.hunt_goal(at(0.0, 0.0)).map_or(f32::MIN, |g| g.x);
        assert!(b < a.x, "kill zone should weaken the pull: {b} vs {}", a.x);
    }

    #[test]
    fn decay_runs_on_the_timer_not_every_frame() {
        let mut maps = InfluenceMaps::new(cfg(), Vec3::ZERO);
        maps.on_noise(at(0.0, 0.0), 10.0);
        let before = maps.grid(InfluenceKind::Noise).max_value();
        maps.update(0.1, Some(Vec3::ZERO));
        assert_eq!(maps.grid(InfluenceKind::Noise).max_value(), before);
        maps.update(0.4, Some(Vec3::ZERO));
        let after = maps.grid(InfluenceKind::Noise).max_value();
        let expected = before * (-cfg().noise.decay_per_second * 0.5).exp();
        assert!((after - expected).abs() < 1e-4, "after {after} expected {expected}");
    }

    #[test]
    fn breaches_pick_the_weak_sector() {
        let mut maps = InfluenceMaps::new(cfg(), Vec3::ZERO);
        assert_eq!(maps.weakest_camp_sector(), None);
        maps.on_breach(Vec2::new(10.0, 0.0), 1.0);
        let weak = maps.weakest_camp_sector().expect("one breach");
        assert_eq!(weak, maps.sectors().sector_of(10.0, 0.0));
    }

    #[test]
    fn kill_zones_are_marked() {
        let mut maps = InfluenceMaps::new(cfg(), Vec3::ZERO);
        maps.on_kill(at(4.0, 4.0));
        assert!(maps.grid(InfluenceKind::KillZone).sample(Vec2::new(4.0, 4.0)) > 0.0);
    }
}
