use super::*;

/// The pose for `spot` in the metro city. None when the city lacks what the spot needs
/// (no avenue, no highway, no jam prop, or no town for `town_view`).
pub fn metro_pose(
    spot: MetroSpot,
    metro: &MetroWorld,
    town_center: Option<Vec2>,
    town_distance: f32,
    eye_height: f32,
) -> Option<MetroPose> {
    match spot {
        MetroSpot::Edge => edge_spot(metro),
        MetroSpot::Core => core_spot(metro),
        MetroSpot::Highway => highway_pose(&metro.highway.points, metro.highway.width),
        MetroSpot::TownView => town_view_spot(metro, town_center, town_distance),
        MetroSpot::Top => top_spot(metro, eye_height),
        MetroSpot::Lobby => lobby_spot(metro),
        MetroSpot::Landmark => landmark_spot(metro, eye_height),
        MetroSpot::Fallen => fallen_spot(metro),
        MetroSpot::Leaning => leaning_spot(metro, eye_height),
        MetroSpot::Burnt => burnt_spot(metro),
        MetroSpot::Carwall => carwall_spot(metro),
        MetroSpot::Camp => camp_spot(metro),
        MetroSpot::Night => core_spot(metro),
        MetroSpot::Herd => herd_pose(metro),
        MetroSpot::Crows | MetroSpot::CrowsUp => crows_pose(metro, spot),
        MetroSpot::Army => army_pose(metro),
        MetroSpot::Hospital
        | MetroSpot::HospitalIn
        | MetroSpot::Police
        | MetroSpot::PoliceIn
        | MetroSpot::Fire
        | MetroSpot::FireIn
        | MetroSpot::Armyline
        | MetroSpot::ArmylineTop => r42_pose(spot, metro, eye_height),
        MetroSpot::Climb
        | MetroSpot::ClimbStairs
        | MetroSpot::ClimbFloor
        | MetroSpot::ClimbRoof
        | MetroSpot::RoofPlanks
        | MetroSpot::FireEscape
        | MetroSpot::Radio => r43_pose(spot, metro),
        MetroSpot::SafeHouse
        | MetroSpot::SafeHouseClaimed
        | MetroSpot::SafeHouseStreet
        | MetroSpot::SafeHouseEdge
        | MetroSpot::SafeHouseBed
        | MetroSpot::RooftopCamp
        | MetroSpot::RooftopTrader
        | MetroSpot::RescueFloor => r44_pose(spot, metro),
        MetroSpot::Park
        | MetroSpot::ParkPond
        | MetroSpot::Stadium
        | MetroSpot::StadiumIn
        | MetroSpot::StadiumNight => r45_pose(spot, metro),
        MetroSpot::Subway
        | MetroSpot::SubwayHall
        | MetroSpot::SubwayPlatform
        | MetroSpot::SubwayTrain
        | MetroSpot::SubwayDark => r46a_pose(spot, metro),
        MetroSpot::WallBack => r47_pose(spot, metro),
        MetroSpot::Tunnel
        | MetroSpot::TunnelDoor
        | MetroSpot::TunnelWreck
        | MetroSpot::TunnelDark
        | MetroSpot::TunnelMouth => r46b_pose(spot, metro),
    }
}

/// At an avenue entrance on the highway edge, looking down the avenue.
fn edge_spot(metro: &MetroWorld) -> Option<MetroPose> {
    let site = &metro.layout.site;
    let center = site.center;
    let streets = &metro.layout.streets;
    let end = site.to_local(*metro.highway.points.last()?);
    let avenue = nearest_avenue(streets, end)?;
    let (entrance, far) = if avenue.a.distance_squared(end) <= avenue.b.distance_squared(end) {
        (avenue.a, avenue.b)
    } else {
        (avenue.b, avenue.a)
    };
    Some(edge_pose(site.to_world(entrance), site.to_world(far), center))
}

/// At the city centre, looking down the nearest avenue.
fn core_spot(metro: &MetroWorld) -> Option<MetroPose> {
    let site = &metro.layout.site;
    let center = site.center;
    let streets = &metro.layout.streets;
    let avenue = nearest_avenue(streets, Vec2::ZERO)?;
    let dir = site.to_world(avenue.b) - site.to_world(avenue.a);
    Some(core_pose(center, dir))
}

/// Where the highway leaves the town, looking toward the skyline.
fn town_view_spot(
    metro: &MetroWorld,
    town_center: Option<Vec2>,
    town_distance: f32,
) -> Option<MetroPose> {
    let site = &metro.layout.site;
    let center = site.center;
    // Where the highway leaves the town: the road cuts through the forest toward the skyline
    let _ = town_distance;
    let start = *metro.highway.points.first().or(town_center.as_ref())?;
    Some(town_view_pose(start, center, 0.0))
}

/// High above the centre, looking along the central avenue.
fn top_spot(metro: &MetroWorld, eye_height: f32) -> Option<MetroPose> {
    let site = &metro.layout.site;
    let center = site.center;
    let streets = &metro.layout.streets;
    // Look along the central avenue: the camera's wall check then finds open air, not a tower
    let avenue = nearest_avenue(streets, Vec2::ZERO)?;
    let back = center - (site.to_world(avenue.b) - site.to_world(avenue.a)).normalize_or(Vec2::X);
    Some(top_pose(center, back, eye_height))
}

/// Inside the tower nearest the centre.
fn lobby_spot(metro: &MetroWorld) -> Option<MetroPose> {
    let center = metro.layout.site.center;
    let tower = metro
        .towers
        .iter()
        .min_by(|a, b| a.pos.distance_squared(center).total_cmp(&b.pos.distance_squared(center)))?;
    Some(lobby_pose(tower))
}

/// At the tallest landmark, looking from its nearest avenue.
fn landmark_spot(metro: &MetroWorld, eye_height: f32) -> Option<MetroPose> {
    let site = &metro.layout.site;
    let streets = &metro.layout.streets;
    let tallest = crate::metro_render::parts::tallest_landmark_index(&metro.towers);
    let tower = tallest
        .and_then(|i| metro.towers.get(i))
        .or_else(|| metro.towers.iter().max_by(|a, b| a.height.total_cmp(&b.height)))?;
    let avenue = nearest_avenue(streets, site.to_local(tower.pos))?;
    Some(landmark_pose(
        tower.pos,
        tower.height,
        site.to_world(avenue.a),
        site.to_world(avenue.b),
        LANDMARK_VIEW_DIST_M,
        eye_height,
    ))
}

/// Looking at the fallen tower from down its street.
fn fallen_spot(metro: &MetroWorld) -> Option<MetroPose> {
    let site = &metro.layout.site;
    let streets = &metro.layout.streets;
    let target = metro.damage.fallen.pos;
    let street = nearest_street(streets, site.to_local(target))?;
    let pos = point_on_segment_at_dist(
        target,
        site.to_world(street.a),
        site.to_world(street.b),
        FALLEN_VIEW_DIST_M,
    );
    // Raised camera so the whole broken section and its rubble read at once.
    let top = TopView { pitch: -18f32.to_radians(), spring: 14.0 }; // new: DECISIONS 2026-11-26
    Some(MetroPose { pos, yaw: yaw_facing(target - pos), top: Some(top), y: None })
}

/// Looking at the leaning tower from its nearest avenue.
fn leaning_spot(metro: &MetroWorld, eye_height: f32) -> Option<MetroPose> {
    let site = &metro.layout.site;
    let streets = &metro.layout.streets;
    let target = metro.damage.leaning.pos;
    let avenue = nearest_avenue(streets, site.to_local(target))?;
    let height = metro
        .towers
        .iter()
        .filter(|t| metro.damage.tower_is_replaced(
            metro.towers.iter().position(|x| std::ptr::eq(x, *t)).unwrap_or(usize::MAX)
        ))
        .map(|t| t.height)
        .fold(60.0f32, f32::max);
    Some(landmark_pose(
        target,
        height,
        site.to_world(avenue.a),
        site.to_world(avenue.b),
        LEANING_VIEW_DIST_M,
        eye_height,
    ))
}

/// Looking at the burnt block from its street.
fn burnt_spot(metro: &MetroWorld) -> Option<MetroPose> {
    let site = &metro.layout.site;
    let streets = &metro.layout.streets;
    let (bx, bz) = metro.damage.burnt_block;
    let block = metro.layout.blocks.iter().find(|b| b.ix == bx && b.iz == bz)?;
    let local_center = (block.rect.0 + block.rect.1) * 0.5;
    let target = site.to_world(local_center);
    let street = nearest_street(streets, local_center)?;
    let pos = point_on_segment_at_dist(
        target,
        site.to_world(street.a),
        site.to_world(street.b),
        BURNT_VIEW_DIST_M,
    );
    Some(MetroPose { pos, yaw: yaw_facing(target - pos), top: None, y: None })
}

/// Looking at the car wall from its street.
fn carwall_spot(metro: &MetroWorld) -> Option<MetroPose> {
    let site = &metro.layout.site;
    let streets = &metro.layout.streets;
    let (cw_pos, _) = car_wall_sites(metro).into_iter().next()?;
    let street = nearest_street(streets, site.to_local(cw_pos))?;
    let pos = point_on_segment_at_dist(
        cw_pos,
        site.to_world(street.a),
        site.to_world(street.b),
        CARWALL_VIEW_DIST_M,
    );
    Some(MetroPose { pos, yaw: yaw_facing(cw_pos - pos), top: None, y: None })
}

/// Looking at the metro camp from its roof deck.
fn camp_spot(metro: &MetroWorld) -> Option<MetroPose> {
    let camp = camp_sites(metro).into_iter().next()?;
    let dir = -tower_front_dir(camp.yaw);
    let camp_xz = camp.pos.xz();
    let pos = camp_xz + dir * CAMP_VIEW_OFFSET_M;
    Some(MetroPose {
        pos,
        yaw: yaw_facing(camp_xz - pos),
        top: Some(TopView { pitch: -30f32.to_radians(), spring: 10.0 }),
        y: Some(camp.pos.y + 0.2), // new: DECISIONS 2026-11-26 (on the roof deck, the hull top)
    })
}
