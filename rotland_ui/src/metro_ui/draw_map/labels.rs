//! Map label texts and the placement helpers that pick them.

use engine::egui::{Pos2, Rect, pos2};
use glam::Vec2;

use super::{LABEL_EDGE_PX, R45_MARK_NEAR_M};

/// Labels for the R45 park and stadium centres, from `park.json` / `stadium.json` (`mapLabel`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct R45MapLabels {
    pub park: String,
    pub stadium: String,
}

/// `p` when it lies in the map frame, else the nearest point of the frame kept `LABEL_EDGE_PX` in.
pub(super) fn frame_point(rect: Rect, p: Pos2) -> Pos2 {
    if rect.contains(p) {
        return p;
    }
    pos2(
        p.x.clamp(rect.min.x + LABEL_EDGE_PX, rect.max.x - LABEL_EDGE_PX),
        p.y.clamp(rect.min.y + LABEL_EDGE_PX, rect.max.y - LABEL_EDGE_PX),
    )
}

/// The R45 label for the mark at `at`: the park label at the park centre, the stadium label at
/// the stadium centre, None anywhere else or when that label is empty.
pub fn r45_label_for(
    at: Vec2,
    park: Option<Vec2>,
    stadium: Option<Vec2>,
    labels: &R45MapLabels,
) -> Option<&str> {
    let near = |c: Option<Vec2>| c.is_some_and(|c| c.distance(at) <= R45_MARK_NEAR_M);
    let text = if near(park) {
        labels.park.as_str()
    } else if near(stadium) {
        labels.stadium.as_str()
    } else {
        ""
    };
    (!text.is_empty()).then_some(text)
}

/// The subway label, from `data/subway.json` (`mapLabel`). Empty = no label.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct R46aMapLabels {
    pub subway: String,
}

/// The R46a subway label for the mark at `at`: the label when `at` is a station centre (one of
/// `centres`), None anywhere else or when the label text is empty.
pub fn r46a_label_for<'a>(at: Vec2, centres: &[Vec2], labels: &'a R46aMapLabels) -> Option<&'a str> {
    let at_centre = centres.iter().any(|c| c.distance(at) <= R45_MARK_NEAR_M);
    (at_centre && !labels.subway.is_empty()).then_some(labels.subway.as_str())
}

/// Labels for the two R44 rooftop towers, from `data/safe_house.json` (`mapLabel`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RooftopMapLabels {
    pub safe_house: String,
    pub rooftop_camp: String,
}

/// The label for `tower`, when it is the safe house tower or the rooftop camp tower.
pub fn rooftop_label_for(
    tower: usize,
    safe: Option<usize>,
    camp: Option<usize>,
    labels: &RooftopMapLabels,
) -> Option<&str> {
    let text = if safe == Some(tower) {
        labels.safe_house.as_str()
    } else if camp == Some(tower) {
        labels.rooftop_camp.as_str()
    } else {
        ""
    };
    (!text.is_empty()).then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::LABEL_EDGE_PX;

    #[test]
    fn rooftop_label_is_only_for_the_right_towers() {
        let labels = RooftopMapLabels { safe_house: "Safe House".into(), rooftop_camp: "Rooftop Camp".into() };
        assert_eq!(rooftop_label_for(3, Some(3), Some(9), &labels), Some("Safe House"));
        assert_eq!(rooftop_label_for(9, Some(3), Some(9), &labels), Some("Rooftop Camp"));
        assert_eq!(rooftop_label_for(4, Some(3), Some(9), &labels), None);
        assert_eq!(rooftop_label_for(3, None, None, &labels), None);
    }

    #[test]
    fn off_frame_label_rides_the_frame_edge_in_its_direction() {
        let rect = Rect::from_min_max(pos2(0.0, 100.0), pos2(500.0, 400.0));
        assert_eq!(frame_point(rect, pos2(250.0, 200.0)), pos2(250.0, 200.0));
        // Above the frame: same x, pinned LABEL_EDGE_PX below the top edge.
        assert_eq!(frame_point(rect, pos2(300.0, -40.0)), pos2(300.0, 100.0 + LABEL_EDGE_PX));
        // Far to the right and below: pinned into the bottom-right corner.
        assert_eq!(frame_point(rect, pos2(900.0, 900.0)), pos2(500.0 - LABEL_EDGE_PX, 400.0 - LABEL_EDGE_PX));
    }

    #[test]
    fn r45_label_is_only_at_the_park_and_stadium_centres() {
        let labels = R45MapLabels { park: "Park".into(), stadium: "Stadium".into() };
        let park = Some(Vec2::new(100.0, 0.0));
        let stadium = Some(Vec2::new(-200.0, 50.0));
        assert_eq!(r45_label_for(Vec2::new(100.0, 0.0), park, stadium, &labels), Some("Park"));
        assert_eq!(r45_label_for(Vec2::new(-200.0, 50.0), park, stadium, &labels), Some("Stadium"));
        assert_eq!(r45_label_for(Vec2::new(0.0, 0.0), park, stadium, &labels), None);
        let blank = R45MapLabels { park: String::new(), stadium: "Stadium".into() };
        assert_eq!(r45_label_for(Vec2::new(100.0, 0.0), park, stadium, &blank), None);
    }

    #[test]
    fn r46a_subway_label_is_only_at_the_station_centres() {
        let labels = R46aMapLabels { subway: "Subway".into() };
        let centres = [Vec2::new(100.0, 0.0), Vec2::new(-200.0, 50.0)];
        assert_eq!(r46a_label_for(centres[0], &centres, &labels), Some("Subway"));
        assert_eq!(r46a_label_for(centres[1], &centres, &labels), Some("Subway"));
        assert_eq!(r46a_label_for(Vec2::new(0.0, 0.0), &centres, &labels), None);
        assert_eq!(r46a_label_for(Vec2::new(-200.0, 60.0), &centres, &labels), None);
        let blank = R46aMapLabels::default();
        assert_eq!(r46a_label_for(centres[0], &centres, &blank), None);
    }

    #[test]
    fn empty_label_text_draws_nothing() {
        let labels = RooftopMapLabels { safe_house: String::new(), rooftop_camp: "Rooftop Camp".into() };
        assert_eq!(rooftop_label_for(3, Some(3), Some(9), &labels), None);
        assert_eq!(rooftop_label_for(9, Some(3), Some(9), &labels), Some("Rooftop Camp"));
    }
}
