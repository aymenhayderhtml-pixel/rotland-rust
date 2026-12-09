//! Radio Distress wiring: the offers refresh at dawn (or when nothing is offered or accepted),
//! and accepted calls drop out with a notice once their survivor is rescued.

use game::rescue::RescueState;
use rotland_ui::camp_ui::{CampScreen, JobTab};

use crate::camp::Camp;

/// Once a frame. Refreshes the offers on a morning, or when no call is offered or accepted and
/// rescue spots remain. A full accepted list never refills the offers.
/// Returns one notice per accepted call that was rescued.
pub fn sync(camp: &mut Camp, rescue: Option<&RescueState>, morning: bool, day: i32) -> Vec<String> {
    let has_spots = rescue.is_some_and(|r| !r.active_spots().is_empty());
    let nothing_listed = camp.distress.offers().is_empty() && camp.distress.accepted().is_empty();
    if morning || (nothing_listed && has_spots) {
        let spots: Vec<(String, String, [f32; 3])> = rescue
            .map(|r| {
                r.active_spots()
                    .iter()
                    .map(|s| (s.id.clone(), s.name.clone(), s.position.to_array()))
                    .collect()
            })
            .unwrap_or_default();
        let seed = camp.bounties.seed();
        camp.distress.refresh_offers(&spots, seed, day);
    }
    let Some(rescue) = rescue else {
        return Vec::new();
    };
    let rescued = camp
        .distress
        .prune_rescued(&|id| rescue.is_rescued(id));
    if !rescued.is_empty() {
        let lead_xp = camp.skills.perks().xp_rewards().camp_job_claim * (rescued.len() as f32);
        camp.skills.add_xp("leadership", lead_xp);
    }
    rescued
        .into_iter()
        .map(|call| format!("Radio call answered: {}", call.name))
        .collect()
}

/// The Job Board screen and tab a world NPC opens: the guild on Field Contracts,
/// the bounty board on Quick Bounties. Other roles open nothing here.
pub fn route_for_role(role: &str) -> Option<(CampScreen, JobTab)> {
    if role == "guild" {
        Some((CampScreen::Bounties, JobTab::Field))
    } else if role.starts_with("bounty") {
        Some((CampScreen::Bounties, JobTab::Quick))
    } else {
        None
    }
}
