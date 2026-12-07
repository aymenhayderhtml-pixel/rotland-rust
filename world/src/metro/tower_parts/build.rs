//! Floor, lobby and crown assembly for [`super::tower_parts_inner`].

use super::*;

/// Shared per-tower values while assembling one tower's parts.
pub(super) struct TowerBuild<'a> {
    pub(super) spot: &'a TowerSpot,
    pub(super) style: &'a StyleDef,
    pub(super) style_key: &'a str,
    pub(super) base_size: u32,
    pub(super) fh: f32,
    pub(super) ground_y: f32,
}

impl TowerBuild<'_> {
    /// Places the lobby interior props in world space around the tower.
    pub(super) fn push_lobby_props(&self, parts: &mut Vec<TowerPart>, lobby_props: &[LobbyProp]) {
        let (sin_y, cos_y) = self.spot.yaw.sin_cos();
        for prop in lobby_props {
            let lx = prop.x * self.base_size as f32;
            let lz = prop.z * self.base_size as f32;
            let wx = self.spot.pos.x + lx * cos_y + lz * sin_y;
            let wz = self.spot.pos.y - lx * sin_y + lz * cos_y;
            parts.push(TowerPart {
                model: prop.model.clone(),
                pos: Vec3::new(wx, self.ground_y, wz),
                yaw: self.spot.yaw + prop.yaw,
                kind: PartKind::Interior,
            });
        }
    }

    /// Setback floor/size pairs, sorted by floor (landmarks only).
    pub(super) fn setback_points(&self, setbacks: &[SetbackSpec]) -> Vec<(u32, u32)> {
        let mut sb_points: Vec<(u32, u32)> = if self.spot.landmark {
            setbacks
                .iter()
                .map(|sb| {
                    let floor = (self.spot.floors as f32 * sb.at_floor).round() as u32;
                    let target = self.base_size as f32 * sb.footprint_share;
                    let size = snap_setback_size(target, self.style);
                    (floor, size)
                })
                .collect()
        } else {
            Vec::new()
        };
        sb_points.sort_by_key(|&(f, _)| f);
        sb_points
    }

    /// Pushes one floor part per storey, honouring setbacks and damage.
    pub(super) fn push_floors(
        &self,
        parts: &mut Vec<TowerPart>,
        sb_points: &[(u32, u32)],
        rng: &mut DotnetRandom,
        damage: DamageMode,
    ) {
        let style_key = self.style_key;
        for i in 0..self.spot.floors {
            let active_sb = sb_points.iter().rfind(|&&(f, _)| i >= f);
            let (cur_size, kind) = match active_sb {
                Some(&(_, sz)) => (sz, PartKind::Setback),
                None => (self.base_size, PartKind::Floor),
            };
            let is_damaged = match damage {
                DamageMode::All => true,
                DamageMode::Share(share) => share > 0.0 && rng.next_double() < f64::from(share),
            };
            let suffix = if is_damaged {
                "_floor_c"
            } else if rng.next(2) == 0 {
                "_floor"
            } else {
                "_floor_b"
            };
            let y = self.ground_y + self.style.base_height + i as f32 * self.fh;
            parts.push(TowerPart {
                model: format!("tw_{style_key}_{cur_size}{suffix}"),
                pos: Vec3::new(self.spot.pos.x, y, self.spot.pos.y),
                yaw: self.spot.yaw,
                kind,
            });
        }
    }

    /// Pushes the crown piece (landmark crown or plain crown).
    pub(super) fn push_crown(
        &self,
        parts: &mut Vec<TowerPart>,
        rng: &mut DotnetRandom,
        is_tallest_landmark: bool,
    ) {
        let style_key = self.style_key;
        let crown_y = self.ground_y + self.style.base_height + self.spot.floors as f32 * self.fh;
        if self.spot.landmark {
            let crown_model = if is_tallest_landmark {
                TALLEST_LANDMARK_CROWN.to_string()
            } else {
                let idx = rng.next(LANDMARK_CROWNS.len() as i32) as usize;
                LANDMARK_CROWNS[idx].to_string()
            };
            parts.push(TowerPart {
                model: crown_model,
                pos: Vec3::new(self.spot.pos.x, crown_y, self.spot.pos.y),
                yaw: self.spot.yaw,
                kind: PartKind::LandmarkCrown,
            });
        } else {
            parts.push(TowerPart {
                model: format!("tw_{style_key}_{}_crown", self.base_size),
                pos: Vec3::new(self.spot.pos.x, crown_y, self.spot.pos.y),
                yaw: self.spot.yaw,
                kind: PartKind::Crown,
            });
        }
    }
}
