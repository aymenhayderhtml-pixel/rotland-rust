//! Train car upgrades bought at stations: armored car, gun turret car, cargo car.

use glam::Vec2;

use super::config::UpgradeConfig;

/// The three upgrades a train car can get.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarUpgrade {
    Armored,
    Turret,
    Cargo,
}

/// Which upgrades the train owns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CarUpgrades {
    pub armored: bool,
    pub turret: bool,
    pub cargo: bool,
}

impl CarUpgrades {
    /// True when the upgrade is already bought.
    pub fn owns(&self, up: CarUpgrade) -> bool {
        match up {
            CarUpgrade::Armored => self.armored,
            CarUpgrade::Turret => self.turret,
            CarUpgrade::Cargo => self.cargo,
        }
    }

    /// The price of one upgrade.
    pub fn cost(up: CarUpgrade, cfg: &UpgradeConfig) -> u32 {
        match up {
            CarUpgrade::Armored => cfg.armored_cost,
            CarUpgrade::Turret => cfg.turret_cost,
            CarUpgrade::Cargo => cfg.cargo_cost,
        }
    }

    /// Buys `up` from `funds`. False when it is already owned or the funds are short.
    pub fn buy(&mut self, up: CarUpgrade, funds: &mut u32, cfg: &UpgradeConfig) -> bool {
        let price = Self::cost(up, cfg);
        if self.owns(up) || *funds < price {
            return false;
        }
        *funds -= price;
        match up {
            CarUpgrade::Armored => self.armored = true,
            CarUpgrade::Turret => self.turret = true,
            CarUpgrade::Cargo => self.cargo = true,
        }
        true
    }

    /// Zombies cannot board an armored train.
    pub fn blocks_zombie_boarding(&self) -> bool {
        self.armored
    }

    /// Extra storage slots from the cargo car.
    pub fn extra_storage_slots(&self, cfg: &UpgradeConfig) -> usize {
        if self.cargo { cfg.cargo_extra_slots } else { 0 }
    }
}

/// The nearest zombie inside the turret's range of the car, as an index into `zombies`.
pub fn turret_target(zombies: &[Vec2], car: Vec2, cfg: &UpgradeConfig) -> Option<usize> {
    let range_sq = cfg.turret_range_m * cfg.turret_range_m;
    zombies
        .iter()
        .enumerate()
        .map(|(i, z)| (i, z.distance_squared(car)))
        .filter(|(_, d)| *d <= range_sq)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}
