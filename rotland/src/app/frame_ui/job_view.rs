//! Job Board data from the game state: the Radio tab rows, the accepted names, and the tab a
//! `--job-tab` flag picks.

use glam::{Vec2, Vec3};
use game::distress::DistressState;
use game::guild::GuildTaskKind;
use game::{JobPinSources, MapBuilding, MapMarker, job_pin_markers};
use rotland_ui::camp_ui::{DistressRow, DistressTabInfo, JobTab};

use crate::app::frame_guild;
use crate::app::state::WorldState;
use crate::app::test_flags::JobTabFlag;
use crate::play::PlayState;

/// The Radio tab snapshot: the offers first, then accepted calls that are no longer offered.
pub fn distress_info(d: &DistressState, max_accepted: usize) -> DistressTabInfo {
    let mut rows: Vec<DistressRow> = d
        .offers()
        .iter()
        .map(|c| DistressRow {
            id: c.id.clone(),
            name: c.name.clone(),
            accepted: d.accepted().iter().any(|a| a.id == c.id),
        })
        .collect();
    for a in d.accepted() {
        if !rows.iter().any(|r| r.id == a.id) {
            rows.push(DistressRow { id: a.id.clone(), name: a.name.clone(), accepted: true });
        }
    }
    DistressTabInfo { rows, accepted: d.accepted().len(), max_accepted }
}

/// Names of the accepted calls, in accept order (HUD tracker rows).
pub fn distress_names(d: &DistressState) -> Vec<String> {
    d.accepted().iter().map(|c| c.name.clone()).collect()
}

/// Maps the `--job-tab` flag to the tab it names.
pub fn tab_for_flag(flag: JobTabFlag) -> JobTab {
    match flag {
        JobTabFlag::Quick => JobTab::Quick,
        JobTabFlag::Field => JobTab::Field,
        JobTabFlag::Radio => JobTab::Radio,
    }
}

/// Applies `--job-tab` (R60-06, fixed R60-11). With `--hub=` the hub Jobs tab picks the tab;
/// otherwise the camp Job Board does, and it is opened when it is not open yet.
pub fn apply_job_tab_flag(
    flag: JobTabFlag,
    hub: Option<&mut crate::hub_ui::HubUiState>,
    camp: &mut Option<crate::camp_ui::CampUiState>,
) {
    let tab = tab_for_flag(flag);
    if let Some(hub) = hub {
        hub.job_tab = tab;
        return;
    }
    match camp.as_mut() {
        Some(state) => state.job_tab = tab,
        None => {
            let mut state = crate::camp_ui::CampUiState::new(crate::camp_ui::CampScreen::Bounties);
            state.job_tab = tab;
            *camp = Some(state);
        }
    }
}

/// Map pins and notices for the accepted jobs (R60-07): guild Explore and Clear, and distress calls.
/// Explore places are only looked up when an Explore job is accepted (the lookup walks the world).
pub fn job_pins(play: &PlayState, world: &WorldState, player_xz: Vec2) -> (Vec<MapMarker>, Vec<String>) {
    let mut explore_names = Vec::new();
    let mut clear_types = Vec::new();
    for task in play.camp.guild.manager().board().active() {
        match &task.kind {
            GuildTaskKind::Explore { place_name } => explore_names.push(place_name.clone()),
            GuildTaskKind::Clear { poi_id } => clear_types.push(poi_id.clone()),
            GuildTaskKind::Kill { .. } | GuildTaskKind::Fetch { .. } => {}
        }
    }
    let explore_places: Vec<(String, Vec3)> = if explore_names.is_empty() {
        Vec::new()
    } else {
        frame_guild::build_places(world).iter().map(|p| (p.name.to_string(), p.position)).collect()
    };
    let distress_spots: Vec<[f32; 3]> = play.camp.distress.accepted().iter().map(|c| c.position).collect();
    let (mut pins, notices) =
        pins_from_parts(player_xz, &explore_names, &clear_types, &explore_places, &play.map.found, &distress_spots);
    // V10 W4 B4: claimed safehouses show on the map and the minimap (a camp icon).
    for claim in play.claims.state.list() {
        pins.push(MapMarker::new(
            game::MapMarkerKind::Camp,
            Vec2::new(claim.x, claim.z),
            "",
            false,
        ));
    }
    (pins, notices)
}

/// Pure: the pins and notices from the parts `job_pins` gathers.
pub fn pins_from_parts(
    player_xz: Vec2,
    explore_names: &[String],
    clear_types: &[String],
    explore_places: &[(String, Vec3)],
    found: &[MapBuilding],
    distress_spots: &[[f32; 3]],
) -> (Vec<MapMarker>, Vec<String>) {
    let src = JobPinSources {
        player_xz,
        explore_places,
        explore_names,
        clear_building_types: clear_types,
        found,
        distress_spots,
    };
    job_pin_markers(&src)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn house(id: &str, x: f32) -> MapBuilding {
        MapBuilding::new(id, "house_small", Vec2::new(x, 0.0), false)
    }

    #[test]
    fn job_screen_job_pins_follow_accepted_guild_and_distress() {
        let explore = vec!["Ashford core".to_string()];
        let clear = vec!["house_small".to_string()];
        let places = vec![("Ashford core".to_string(), Vec3::new(5.0, 0.0, 6.0))];
        let found = vec![house("a", 40.0)];
        let spots = vec![[1.0, 2.0, 3.0]];
        let (pins, notices) = pins_from_parts(Vec2::ZERO, &explore, &clear, &places, &found, &spots);
        assert_eq!(pins.len(), 3);
        assert!(notices.is_empty());
        assert!(pins.iter().all(|p| p.kind == game::MapMarkerKind::Job));
    }

    #[test]
    fn job_screen_clear_without_known_building_is_notice_only() {
        let clear = vec!["gas_station".to_string()];
        let (pins, notices) = pins_from_parts(Vec2::ZERO, &[], &clear, &[], &[], &[]);
        assert!(pins.is_empty());
        assert_eq!(notices.len(), 1);
    }
}

#[cfg(test)]
mod job_fix_tests {
    use super::*;
    use crate::hub_ui::{HubScreen, HubTab, HubUiState};

    #[test]
    fn job_fix_job_tab_flag_sets_the_hub_jobs_tab_and_keeps_camp_closed() {
        let mut hub = HubUiState::new(HubScreen::Tab(HubTab::Bounties));
        let mut camp = None;
        apply_job_tab_flag(JobTabFlag::Radio, Some(&mut hub), &mut camp);
        assert_eq!(hub.job_tab, JobTab::Radio);
        assert!(camp.is_none());
    }

    #[test]
    fn job_fix_job_tab_flag_opens_the_camp_board_without_a_hub() {
        let mut camp = None;
        apply_job_tab_flag(JobTabFlag::Field, None, &mut camp);
        assert_eq!(camp.as_ref().map(|c| c.job_tab), Some(JobTab::Field));
    }
}
