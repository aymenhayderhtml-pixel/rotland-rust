//! Where the player stands for the mall spots (V10 W6 W4D): `inside` is in the middle of the
//! ground atrium, facing along the building; `entrance` is on the street in front of the door. The
//! teleport itself is a dev-flag helper (`app/test_flags/mall.rs`) because it needs the streaming
//! teleport.

use glam::{Vec2, Vec3};
use world::mall::{self as world_mall, MallConfig, MallSite};

/// A spot in the mall's picture set. Parsed from `--mall[=inside|entrance]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MallSpot {
    Inside,
    Entrance,
}

impl MallSpot {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "inside" | "in" | "" => Some(Self::Inside),
            "entrance" | "door" | "outside" => Some(Self::Entrance),
            _ => None,
        }
    }
}

/// Where a spot stands: the world ground position (x, z), the yaw to face, and a point inside the
/// mall whose floor is looked for (`None` for the entrance, which stands on the ground).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MallPose {
    pub xz: Vec2,
    pub yaw: f32,
    pub probe: Option<Vec3>,
}

/// The pose of a spot in the world.
pub fn pose(spot: MallSpot, cfg: &MallConfig, site: &MallSite) -> Option<MallPose> {
    match spot {
        MallSpot::Inside => {
            let part = world_mall::part_index(cfg, &cfg.spot_room)?;
            let r = cfg.rooms.get(part)?;
            let local = Vec3::new(
                (r.rect[0] + r.rect[2]) * 0.5,
                world_mall::room_floor(cfg, r),
                (r.rect[1] + r.rect[3]) * 0.5,
            );
            let dir = Vec3::new(cfg.spot_facing[0], 0.0, cfg.spot_facing[1]);
            let at = site.to_world(local);
            let ahead = site.to_world(local + dir);
            let d = ahead - at;
            // Probe a bit above the floor: a ray from exactly the floor surface may start on it.
            Some(MallPose {
                xz: Vec2::new(at.x, at.z),
                yaw: (-d.x).atan2(-d.z),
                probe: Some(at + Vec3::Y * 1.5),
            })
        }
        MallSpot::Entrance => {
            let r = cfg.room(&cfg.entrance)?;
            let local = Vec3::new(r.rect[0] - 4.0, 0.0, (r.rect[1] + r.rect[3]) * 0.5);
            let at = site.to_world(local);
            let ahead = site.to_world(local + Vec3::X);
            let d = ahead - at;
            Some(MallPose {
                xz: Vec2::new(at.x, at.z),
                yaw: (-d.x).atan2(-d.z),
                probe: None,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site() -> MallSite {
        MallSite {
            origin: Vec3::new(10.0, 2.0, -5.0),
            yaw: 0.7,
            biome: world::BiomeId::Plains,
        }
    }

    #[test]
    fn the_inside_spot_is_inside_the_mall() {
        let cfg = MallConfig::load().expect("data/mall.json");
        let s = site();
        let pose = pose(MallSpot::Inside, &cfg, &s).expect("a pose");
        let at = Vec3::new(pose.xz.x, s.origin.y, pose.xz.y);
        let part = world_mall::part_at(&cfg, s.to_local(at)).expect("the spot is in a room");
        assert_eq!(cfg.rooms[part].id, cfg.spot_room);
        assert!(pose.probe.is_some());
    }

    #[test]
    fn the_entrance_spot_is_in_front_of_the_entrance() {
        let cfg = MallConfig::load().expect("data/mall.json");
        let s = site();
        let pose = pose(MallSpot::Entrance, &cfg, &s).expect("a pose");
        let local = s.to_local(Vec3::new(pose.xz.x, 0.0, pose.xz.y));
        let r = cfg.room(&cfg.entrance).expect("entrance");
        assert!(local.x < r.rect[0], "{} < {}", local.x, r.rect[0]);
        assert!(pose.probe.is_none());
    }
}
