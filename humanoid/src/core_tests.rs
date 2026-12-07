//! Unit tests for the animation core foundation (masks, pose pool, layers, full-body, events, config).

use glam::{Mat4, Quat, Vec3};
use pack::{Channel, ChannelKind, Clip, Interpolation, Joint, Skeleton};

mod animator_tests;
mod blend_tests;
mod golden_tests;
mod pose_tests;

fn make_skeleton() -> Skeleton {
    let joint = |name: &str, parent: Option<u16>, y: f32| Joint {
        name: name.into(),
        parent,
        inverse_bind: Mat4::from_translation(Vec3::new(0.0, -y, 0.0)).to_cols_array(),
        rest_translation: [0.0, if parent.is_some() { 0.4 } else { 0.0 }, 0.0],
        rest_rotation: [0.0, 0.0, 0.0, 1.0],
        rest_scale: [1.0, 1.0, 1.0],
    };
    Skeleton {
        joints: vec![
            joint("root", None, 0.0),
            joint("hips", Some(0), 0.4),
            joint("thigh_L", Some(1), 0.8),
            joint("spine", Some(1), 0.8),
            joint("chest", Some(3), 1.2),
            joint("head", Some(4), 1.6),
            joint("hand_R", Some(4), 1.6),
        ],
    }
}

fn rot_clip(name: &str, duration: f32, joint: u16, angle_start: f32, angle_end: f32) -> Clip {
    let q0 = Quat::from_rotation_y(angle_start).to_array();
    let q1 = Quat::from_rotation_y(angle_end).to_array();
    Clip {
        name: name.into(),
        duration,
        channels: vec![
            Channel {
                joint,
                kind: ChannelKind::Rotation,
                interpolation: Interpolation::Linear,
                times: vec![0.0, duration],
                values: vec![q0, q1],
            },
            Channel {
                joint: 1,
                kind: ChannelKind::Translation,
                interpolation: Interpolation::Linear,
                times: vec![0.0, duration],
                values: vec![[0.0, 0.4, 0.0, 0.0], [0.0, 0.4 + angle_end * 0.1, 0.0, 0.0]],
            },
        ],
    }
}

fn assert_skins_close(a: &[Mat4], b: &[Mat4], eps: f32, label: &str) {
    assert_eq!(a.len(), b.len(), "{label}: length mismatch");
    for (i, (ma, mb)) in a.iter().zip(b).enumerate() {
        assert!(ma.abs_diff_eq(*mb, eps), "{label}: joint {i} mismatch\n  a={ma:?}\n  b={mb:?}");
    }
}
