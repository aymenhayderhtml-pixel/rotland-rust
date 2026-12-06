use super::*;

/// Inside the ground-floor lobby at `tower.pos`, facing its street door.
pub fn lobby_pose(tower: &TowerSpot) -> MetroPose {
    let front_dir = tower_front_dir(tower.yaw);
    MetroPose { pos: tower.pos, yaw: yaw_facing(front_dir), top: None, y: None }
}

/// Point on segment `(seg_a, seg_b)` at `dist_m` from `target` (closest point if perpendicular >= `dist_m`).
pub(super) fn point_on_segment_at_dist(target: Vec2, seg_a: Vec2, seg_b: Vec2, dist_m: f32) -> Vec2 {
    let ab = seg_b - seg_a;
    let len_sq = ab.length_squared();
    let closest = if len_sq < 1e-6 {
        seg_a
    } else {
        let t = ((target - seg_a).dot(ab) / len_sq).clamp(0.0, 1.0);
        seg_a + ab * t
    };
    let d_perp = closest.distance(target);
    if d_perp < dist_m && len_sq >= 1e-6 {
        let along = (dist_m * dist_m - d_perp * d_perp).sqrt();
        let dir = ab / len_sq.sqrt();
        let mid = (seg_a + seg_b) * 0.5;
        let p1 = closest + dir * along;
        let p2 = closest - dir * along;
        if p1.distance_squared(mid) <= p2.distance_squared(mid) { p1 } else { p2 }
    } else {
        closest
    }
}

/// On the avenue `(ave_a, ave_b)` `dist_m` from `tower_pos`, facing the tower and aiming at 85% of `tower_height`.
pub fn landmark_pose(
    tower_pos: Vec2,
    tower_height: f32,
    ave_a: Vec2,
    ave_b: Vec2,
    dist_m: f32,
    eye_height: f32,
) -> MetroPose {
    let pos = point_on_segment_at_dist(tower_pos, ave_a, ave_b, dist_m);
    let horiz = pos.distance(tower_pos).max(1.0);
    let pitch = ((tower_height * LANDMARK_AIM_SHARE - eye_height) / horiz).atan();
    MetroPose {
        pos,
        yaw: yaw_facing(tower_pos - pos),
        top: Some(TopView { pitch, spring: LANDMARK_SPRING_M }),
        y: None,
    }
}

/// Nearest tower of `style` to `center`. None when the city has no tower of that style.
pub fn nearest_tower_of_style(
    towers: &[TowerSpot],
    center: Vec2,
    style: TowerStyle,
) -> Option<&TowerSpot> {
    towers
        .iter()
        .filter(|t| t.style == style)
        .min_by(|a, b| a.pos.distance_squared(center).total_cmp(&b.pos.distance_squared(center)))
}

/// On the street in front of `tower`, facing its facade.
pub fn style_pose(tower: &TowerSpot) -> MetroPose {
    let front_dir = tower_front_dir(tower.yaw);
    let pos = tower.pos + front_dir * (tower.half.y + STYLE_STREET_DIST_M);
    MetroPose { pos, yaw: yaw_facing(-front_dir), top: None, y: None }
}
