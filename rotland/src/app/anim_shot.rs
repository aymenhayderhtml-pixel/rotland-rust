//! Dev-only animation screenshot helpers (`--pose`, `--weapon`, `--cam-yaw`, `--block`, `--sprint`).
//!
//! All flags default to off so normal gameplay is untouched.

mod apply;
mod pose;
mod state;

#[allow(unused_imports)]
pub use apply::{apply_pending_pose, apply_pose, weapon_hand_change};
#[allow(unused_imports)]
pub use pose::{PoseLayer, PoseSpec};
#[allow(unused_imports)]
pub(crate) use pose::{is_full_body_clip, parse_pose_flag, resolve_pose_time};
pub use state::AnimShotState;

#[cfg(test)]
mod tests {
    use super::*;
    use engine::EngineArgs;
    use engine::anim::Rig;
    use glam::{Mat4, Quat};
    use humanoid::{HumanoidAnimator, LayerId, Locomotion, MaskId};
    use pack::{Channel, ChannelKind, Clip, Interpolation, Joint, Skeleton};
    use std::f32::consts::{FRAC_PI_2, PI};

    fn make_joint(name: &str, parent: Option<u16>) -> Joint {
        Joint {
            name: name.into(),
            parent,
            inverse_bind: Mat4::IDENTITY.to_cols_array(),
            rest_translation: [0.0, 0.0, 0.0],
            rest_rotation: [0.0, 0.0, 0.0, 1.0],
            rest_scale: [1.0, 1.0, 1.0],
        }
    }

    fn test_skeleton() -> Skeleton {
        Skeleton {
            joints: vec![
                make_joint("root", None),      // 0
                make_joint("hips", Some(0)),   // 1
                make_joint("thigh_L", Some(1)),// 2
                make_joint("spine", Some(1)),  // 3
                make_joint("upper_arm_R", Some(3)), // 4
            ],
        }
    }

    fn rot_channel(joint: u16, times: Vec<f32>, angles_x: Vec<f32>) -> Channel {
        Channel {
            joint,
            kind: ChannelKind::Rotation,
            interpolation: Interpolation::Linear,
            times,
            values: angles_x
                .into_iter()
                .map(|a| Quat::from_rotation_x(a).to_array())
                .collect(),
        }
    }

    #[test]
    fn parses_pose_flag_with_and_without_time() {
        assert_eq!(
            parse_pose_flag("block_2h"),
            Some(PoseSpec {
                clip: "block_2h".into(),
                time: None,
            })
        );
        assert_eq!(
            parse_pose_flag("melee_2h_b@0.35"),
            Some(PoseSpec {
                clip: "melee_2h_b".into(),
                time: Some(0.35),
            })
        );
        assert_eq!(
            parse_pose_flag("eat@-0.5"),
            Some(PoseSpec {
                clip: "eat".into(),
                time: Some(0.0),
            })
        );
        assert_eq!(parse_pose_flag(""), None);
        assert_eq!(parse_pose_flag("@0.5"), None);
        assert_eq!(parse_pose_flag("eat@"), None);
        assert_eq!(parse_pose_flag("eat@nope"), None);
    }

    #[test]
    fn parses_anim_shot_flags_from_engine_args() {
        let empty = AnimShotState::from_args(&EngineArgs::parse(vec![]));
        assert_eq!(empty, AnimShotState::default());
        assert!(!empty.is_pose_frozen());

        let args = EngineArgs::parse(vec![
            "--shot=/tmp/x.png".into(),
            "--pose=death_back@0.8".into(),
            "--weapon=bat".into(),
            "--cam-yaw=90".into(),
            "--block".into(),
            "--sprint".into(),
        ]);
        let state = AnimShotState::from_args(&args);
        assert_eq!(
            state.pose,
            Some(PoseSpec {
                clip: "death_back".into(),
                time: Some(0.8),
            })
        );
        assert_eq!(state.weapon.as_deref(), Some("bat"));
        assert!((state.cam_yaw_rad.unwrap() - FRAC_PI_2).abs() < 1e-5);
        assert!(state.block);
        assert!(state.sprint);
    }

    #[test]
    fn upper_body_clip_uses_upper_mask_and_preserves_idle_legs() {
        let skel = test_skeleton();
        let rig = Rig::new(&skel);
        let idle = Clip {
            name: "idle".into(),
            duration: 1.0,
            channels: vec![rot_channel(2, vec![0.0, 1.0], vec![0.4, 0.4])],
        };
        let block_2h = Clip {
            name: "block_2h".into(),
            duration: 0.5,
            channels: vec![
                // Unkeyed lower bone exported at rest pose by Blender baker
                rot_channel(2, vec![0.0], vec![0.0]),
                rot_channel(4, vec![0.0, 0.5], vec![0.2, 1.0]),
            ],
        };
        assert!(!is_full_body_clip(&block_2h, Some(&skel)));

        let mut anim = HumanoidAnimator::new(&skel, &[idle, block_2h.clone()]);
        let spec = PoseSpec {
            clip: "block_2h".into(),
            time: None,
        };
        let applied = apply_pose(&mut anim, &block_2h, Some(&skel), &spec);
        assert_eq!(applied, Some((PoseLayer::UpperAction, 0.25)));
        assert_eq!(anim.layers().get(LayerId::FullBody).mask, MaskId::Upper);

        let mut skin = vec![Mat4::IDENTITY; rig.joint_count()];
        anim.write_skin(&rig, &mut skin);

        // Lower body (thigh_L = 2) keeps idle's 0.4 rad rotation, not block_2h's rest 0.0
        let thigh_rot = Quat::from_mat4(&rig.joint_model_matrix(&skin, 2));
        let expected_thigh = Quat::from_rotation_x(0.4);
        assert!(thigh_rot.dot(expected_thigh).abs() > 0.999);

        // Stepping with dt=0.0 keeps the pose completely frozen
        anim.update(0.0, Locomotion::default());
        let mut skin_after = vec![Mat4::IDENTITY; rig.joint_count()];
        anim.write_skin(&rig, &mut skin_after);
        assert_eq!(skin, skin_after);
    }

    #[test]
    fn full_body_clip_uses_full_mask_and_overrides_legs() {
        let skel = test_skeleton();
        let rig = Rig::new(&skel);
        let idle = Clip {
            name: "idle".into(),
            duration: 1.0,
            channels: vec![rot_channel(2, vec![0.0, 1.0], vec![0.4, 0.4])],
        };
        let death = Clip {
            name: "death_back".into(),
            duration: 1.3,
            channels: vec![
                rot_channel(1, vec![0.0, 1.3], vec![0.0, -1.2]),
                rot_channel(2, vec![0.0, 1.3], vec![0.0, 0.8]),
            ],
        };
        assert!(is_full_body_clip(&death, Some(&skel)));

        let mut anim = HumanoidAnimator::new(&skel, &[idle, death.clone()]);
        let spec = PoseSpec {
            clip: "death_back".into(),
            time: Some(1.3),
        };
        let applied = apply_pose(&mut anim, &death, Some(&skel), &spec);
        assert_eq!(applied, Some((PoseLayer::FullBody, 1.3)));
        assert_eq!(anim.layers().get(LayerId::FullBody).mask, MaskId::Full);

        let mut skin = vec![Mat4::IDENTITY; rig.joint_count()];
        anim.write_skin(&rig, &mut skin);
        let expected = Quat::from_rotation_x(-1.2) * Quat::from_rotation_x(0.8);
        let thigh_world = Quat::from_mat4(&rig.joint_model_matrix(&skin, 2));
        assert!(thigh_world.dot(expected).abs() > 0.999);
    }

    #[test]
    fn pose_defaults_to_middle_and_clamps_out_of_range() {
        assert_eq!(resolve_pose_time(None, 1.5), 0.75);
        assert_eq!(resolve_pose_time(Some(5.0), 1.5), 1.5);
        assert_eq!(resolve_pose_time(Some(-1.0), 1.5), 0.0);
        assert_eq!(resolve_pose_time(None, 0.0), 0.0);
    }

    #[test]
    fn camera_orbit_and_actions_match_conventions() {
        let mut shot = AnimShotState::from_args(&EngineArgs::parse(vec![
            "--cam-yaw=180".into(),
            "--block".into(),
            "--sprint".into(),
        ]));
        assert!((shot.orbit_camera_yaw(0.0).unwrap() - PI).abs() < 1e-5);
        shot.cam_yaw_rad = Some(90.0f32.to_radians());
        assert!((shot.orbit_camera_yaw(0.0).unwrap() - FRAC_PI_2).abs() < 1e-5);

        let mut actions = game::Actions::default();
        shot.apply_actions(&mut actions, true);
        assert!(actions.aim);
        assert!(actions.sprint);
        assert_eq!(actions.move_vec.y, -1.0);
    }
}
