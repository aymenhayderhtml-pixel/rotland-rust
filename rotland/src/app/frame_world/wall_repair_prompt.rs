//! Camp wall repair prompt and E action when standing near a damaged wall (R58-07).

use super::super::state::{ActorsState, PlaySide, UiState, WorldState};
use super::focus::Focus;

/// Formats the wall-repair interaction prompt based on available materials.
fn repair_prompt(hp: f32, max: f32, wood: u32, scrap: u32) -> String {
    if wood > 0 || scrap > 0 {
        format!("[E] Repair walls  {hp:.0}/{max:.0}  (wood {wood}, scrap {scrap})")
    } else {
        format!("Walls {hp:.0}/{max:.0}: bring wood or scrap metal to repair")
    }
}

/// Formats the consumed repair items list, e.g. `"5 wood"` or `"3 wood, 2 scrap metal"`.
fn format_taken(taken: &[(String, u32)]) -> String {
    taken
        .iter()
        .map(|(id, count)| format!("{count} {}", id.replace('_', " ")))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Shows the wall-repair prompt when near damaged camp walls and repairs on E press.
pub(super) fn repair_block(
    play: &mut PlaySide,
    actors: &ActorsState,
    world: &WorldState,
    ui: &mut UiState,
    focus: &mut Focus,
) {
    if ui.screen_open() || ui.e_used {
        return;
    }
    let Some(play_state) = play.play.as_mut() else {
        return;
    };
    let Some(site) = world.world_gen.as_ref().and_then(|g| g.settlements().first()) else {
        return;
    };
    let wall_hp = play_state.camp.upgrades.wall_hp;
    let wall_max = play_state.camp.effects().wall_hp_max;
    if play_state.camp.upgrades.walls_level == 0 || wall_hp >= wall_max {
        return;
    }
    if play_state.picked_up
        || focus.npc.is_some()
        || focus.shopkeeper.is_some()
        || focus.car_prompt.is_some()
        || focus.corpse_prompt.is_some()
        || play_state.has_prompt()
    {
        return;
    }
    let radius = play_state
        .camp
        .upgrade_view
        .layout_ref()
        .map_or(20.0, |l| l.wall_radius); // data: camp_layout.json wallRadius
    let reach = play_state.camp.nights.config().repair_reach_m;
    if game::camp_nights::ring_distance(site.center, site.yaw, radius, actors.player) > reach {
        return;
    }

    let wood = play_state.inventory.count("wood");
    let scrap = play_state.inventory.count("scrap_metal");
    play_state.set_prompt(repair_prompt(wall_hp, wall_max, wood, scrap));

    if focus.pressed {
        ui.e_used = true;
        let crate::play::PlayState {
            camp,
            inventory,
            hotbar,
            ..
        } = play_state;
        if let Some((hp, taken)) = camp.repair_walls_from_bag(inventory) {
            hotbar.on_inventory_changed(inventory);
            play_state.show_toast(format!(
                "Walls repaired: +{hp:.0} HP ({})",
                format_taken(&taken)
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn night_look_wiring_prompt_shows_materials_when_present() {
        assert_eq!(
            repair_prompt(320.0, 500.0, 8, 2),
            "[E] Repair walls  320/500  (wood 8, scrap 2)"
        );
        assert_eq!(
            repair_prompt(100.0, 500.0, 0, 3),
            "[E] Repair walls  100/500  (wood 0, scrap 3)"
        );
    }

    #[test]
    fn night_look_wiring_prompt_asks_for_materials_when_empty() {
        assert_eq!(
            repair_prompt(240.0, 500.0, 0, 0),
            "Walls 240/500: bring wood or scrap metal to repair"
        );
    }

    #[test]
    fn night_look_wiring_prompt_formats_taken_toast_list() {
        let taken = vec![("wood".to_string(), 5), ("scrap_metal".to_string(), 2)];
        assert_eq!(format_taken(&taken), "5 wood, 2 scrap metal");
    }
}
