//! Track pieces and station props for one chunk.

use glam::{IVec2, Vec3};

use crate::scatter::PropInstance;

use super::data::RailData;
use super::line::{RailLine, chunk_of};

/// Model names placed by the rail line.
pub const TRACK_MODEL: &str = "train_track";
pub const PLATFORM_MODEL: &str = "train_platform";
pub const SHELTER_MODEL: &str = "train_shelter";
pub const SIGN_MODEL: &str = "train_sign";
// new: DECISIONS 2026-12-07 (shelter and sign spots behind the platform edge)
const SHELTER_INWARD_M: f32 = 1.1;
// new: DECISIONS 2026-12-07 (shelter and sign spots behind the platform edge)
const SIGN_INWARD_M: f32 = 2.2;

/// One track piece every `track_piece_m` metres of the segments touching `coord`.
pub fn track_props_in_chunk(
    line: &RailLine,
    data: &RailData,
    coord: IVec2,
    height: &dyn Fn(f32, f32) -> f32,
) -> Vec<PropInstance> {
    if line.is_empty() {
        return Vec::new();
    }
    let piece = data.track_piece_m;
    let mut props = Vec::new();
    for &i in line.segments_in_chunk(coord) {
        let s0 = line.arc_at(i);
        let s1 = s0 + line.segment_len(i);
        let mut k = (s0 / piece).ceil() as i32;
        while (k as f32) * piece < s1 - 1e-3 {
            let s = (k as f32) * piece;
            let tp = line.point_at(s);
            if chunk_of(tp.pos) == coord {
                let y = height(tp.pos.x, tp.pos.y);
                props.push(PropInstance::new(
                    TRACK_MODEL,
                    Vec3::new(tp.pos.x, y, tp.pos.y),
                    tp.yaw,
                    1.0,
                ));
            }
            k += 1;
        }
    }
    props
}

/// The platform, shelter and sign of every station in `coord`.
pub fn station_props_in_chunk(
    line: &RailLine,
    data: &RailData,
    coord: IVec2,
    height: &dyn Fn(f32, f32) -> f32,
) -> Vec<PropInstance> {
    let mut props = Vec::new();
    for st in line.stations() {
        let platform = st.pos + st.inward * data.platform_offset_m;
        if chunk_of(platform) != coord {
            continue;
        }
        let y = height(platform.x, platform.y);
        let base = Vec3::new(platform.x, y, platform.y);
        props.push(PropInstance::new(PLATFORM_MODEL, base, st.yaw, 1.0));
        props.push(PropInstance::new(
            SHELTER_MODEL,
            base + Vec3::new(st.inward.x, 0.0, st.inward.y) * SHELTER_INWARD_M,
            st.yaw,
            1.0,
        ));
        let sign = st.pos + st.inward * (data.platform_offset_m + SIGN_INWARD_M);
        let sy = height(sign.x, sign.y);
        props.push(PropInstance::new(
            SIGN_MODEL,
            Vec3::new(sign.x, sy, sign.y),
            st.yaw + std::f32::consts::PI,
            1.0,
        ));
    }
    props
}
