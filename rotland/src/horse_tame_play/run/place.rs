use super::*;

/// Places the player for a tame test pose and sets up what it needs. `None` when no real horse is
/// near yet (the caller waits and tries again). Follow and stay need no herd: they spawn a tamed
/// horse three metres to the player's right. Returns the player's position and yaw.
pub fn place_pose(
    pose: TestPose,
    sim: &mut HorseSim,
    player: Vec3,
    player_yaw: f32,
    bag: &mut Inventory,
    ground: &dyn Fn(f32, f32) -> f32,
) -> Option<(Vec3, f32)> {
    match pose {
        TestPose::Follow | TestPose::Stay => {
            let mode = if pose == TestPose::Follow { HorseMode::Follow } else { HorseMode::Stay };
            let forward = Vec2::new(-player_yaw.sin(), -player_yaw.cos());
            let right = Vec2::new(-forward.y, forward.x);
            let at = Vec2::new(player.x, player.z) + right * SIDE_M;
            let pos = Vec3::new(at.x, ground(at.x, at.y), at.y);
            sim.tamed = Some(TamedHorse {
                id: TEST_TAMED_ID,
                wild_uid: None,
                coat: HorseCoat::Bay,
                name: "Bay horse".to_string(),
                mode,
                position: pos,
                yaw: yaw_facing(-forward),
                clip: "idle".to_string(),
                speed: 0.0,
            });
            sim.tamed_draw_clip = "idle".to_string();
            Some((player, player_yaw))
        }
        TestPose::Scare => {
            // The player stands where the flag put it, 25 m from the herd; the herd must exist first (R51-07)
            nearest_wild(sim, player, f32::MAX)?;
            Some((player, player_yaw))
        }
        TestPose::Approach | TestPose::Feed | TestPose::Tame => {
            let (id, _) = nearest_wild(sim, player, f32::MAX)?;
            let horse = sim.live_wild(id)?.position;
            let back = Vec2::new(player.x - horse.x, player.z - horse.z).normalize_or(Vec2::X);
            let dist = if pose == TestPose::Feed { STAND_M } else { POSE_DIST_M };
            let at = Vec2::new(horse.x, horse.z) + back * dist;
            match pose {
                TestPose::Feed => {
                    bag.add("apple", 3);
                }
                TestPose::Tame => {
                    bag.add("apple", START_APPLES);
                }
                _ => {}
            }
            let pos = Vec3::new(at.x, ground(at.x, at.y), at.y);
            Some((pos, yaw_facing(-back)))
        }
    }
}
