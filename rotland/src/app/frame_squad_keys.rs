//! R59-07: the squad order key (N). One press switches every nearby recruit that cycles between
//! Follow, Hold and Stay back. Stay and Guard recruits are left alone. The rule is pure (`plan_squad_order`).

use std::collections::HashMap;

use engine::Input;
use game::guild::companion::order_keys::{cycles, in_order_range, next_order, order_message};
use game::guild::companion::{CompanionConfig, CompanionSquad};
use game::guild::RecruitOrder;
use glam::{Vec2, Vec3};
use winit::keyboard::KeyCode;

use super::state::{ActorsState, PlaySide, UiState};

/// One hired recruit as the squad key sees it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SquadMember {
    pub id: String,
    pub order: RecruitOrder,
    pub pos: Vec3,
}

/// The result of one squad key press: the new order, and the indices (into the members) it changes.
#[derive(Debug, PartialEq)]
pub(super) struct SquadPlan {
    pub order: RecruitOrder,
    pub changed: Vec<usize>,
}

/// Pure rule: the recruits within `orderRangeM` that cycle are changed. The first of them sets the
/// new order. When none cycles, nothing changes and the order is Follow.
pub(super) fn plan_squad_order(
    members: &[SquadMember],
    player: Vec3,
    cfg: &CompanionConfig,
) -> SquadPlan {
    let changed: Vec<usize> = members
        .iter()
        .enumerate()
        .filter(|(_, m)| cycles(m.order) && in_order_range(planar(m.pos, player), cfg))
        .map(|(i, _)| i)
        .collect();
    let order = changed
        .first()
        .map_or(RecruitOrder::Follow, |&i| next_order(members[i].order));
    SquadPlan { order, changed }
}

fn planar(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}

/// Handles the squad key for one frame: plans the change, applies it, and shows the HUD message.
pub(super) fn on_squad_key(input: &Input, ui: &UiState, actors: &ActorsState, play: &mut PlaySide) {
    let key = ui
        .menus
        .as_ref()
        .and_then(|m| m.keys.keycode_of("squad_order"))
        .unwrap_or(KeyCode::KeyN);
    let blocked = ui.screen_open() || ui.menus.as_ref().is_some_and(|m| m.is_open());
    if !input.pressed(key) || blocked {
        return;
    }
    let player = actors.player_ctrl.as_ref().map(|p| p.position);
    let (Some(pl), Some(squad), Some(player)) =
        (play.play.as_mut(), play.companions.as_mut(), player)
    else {
        return;
    };
    let positions: HashMap<String, Vec3> = squad.draws().map(|d| (d.id, d.position)).collect();
    let members: Vec<SquadMember> = pl
        .camp
        .guild
        .manager()
        .recruits()
        .hired()
        .iter()
        .filter_map(|r| {
            positions.get(&r.id).map(|&pos| SquadMember {
                id: r.id.clone(),
                order: CompanionSquad::order_of_state(r.state),
                pos,
            })
        })
        .collect();
    let plan = plan_squad_order(&members, player, squad.config());
    for &i in &plan.changed {
        let m = &members[i];
        if let Err(e) = pl.camp.guild.set_recruit_order(&m.id, plan.order) {
            log::warn!("squad order for {} failed: {e}", m.id);
            continue;
        }
        if plan.order == RecruitOrder::Hold {
            squad.hold_here(&m.id, m.pos);
        }
    }
    pl.show_toast(order_message(plan.order, plan.changed.len()));
}

#[cfg(test)]
#[path = "frame_squad_keys_tests.rs"]
mod tests;
