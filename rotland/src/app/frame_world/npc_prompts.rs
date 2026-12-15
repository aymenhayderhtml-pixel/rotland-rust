//! Dog, camp person, shopkeeper and ladder prompts for one frame.

use engine::Input;
use game::horses::care::SADDLE_ITEM;

use super::super::state::{ActorsState, PlaySide, UiState, WorldState};
use super::focus::Focus;
use crate::horse_care_play::{self, HorseGround};
use crate::{camp_ui, hub_ui};

mod prompts;

use self::prompts::{camp_npc_prompt, dealer_block, dog_breeder_prompt, ladder_prompt};

/// The dog's menu, the camp people's and shopkeepers' prompts, and the nearest ladder end.
pub(super) fn npc_block(
    input: &Input,
    play: &mut PlaySide,
    actors: &mut ActorsState,
    world: &WorldState,
    ui: &mut UiState,
    focus: &mut Focus,
) {
    let pressed = focus.pressed;
    let ppos = focus.ppos;
    let facing = focus.facing;
    let rescue_free = focus.rescue_free;
    let mut other_dist = focus.other_dist;
    let npc = focus.npc.take();
    let shopkeeper = focus.shopkeeper.take();
    if let Some(play_state) = play.play.as_mut() {
        // V10 P3 RG: a downed camp member is helped up with E before the countdown ends.
        if let Some(npcs) = actors.camp_npcs.as_mut() {
            let nearest = npcs
                .director
                .morale_downed()
                .iter()
                .filter_map(|d| {
                    npcs.director
                        .residents()
                        .iter()
                        .find(|r| r.id == d.id)
                        .map(|r| (d.id.clone(), r.position.distance(ppos)))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((id, dist)) = nearest.filter(|(_, dist)| *dist <= 3.0) {
                play_state.set_prompt(format!("[E] Help {id}"));
                other_dist = other_dist.min(dist);
                if pressed && !ui.e_used {
                    ui.e_used = true;
                    npcs.director.morale_help(&id);
                    play_state.show_toast(format!("{id} is back on their feet"));
                }
            }
        }
        // E on the player's own dog opens its menu (Godot DogMenu)
        if let (None, Some(d)) = (&npc, actors.dogs.as_ref())
            && rescue_free
            && let Some((_, name)) = d.own_dog_in_front(ppos, facing)
        {
            play_state.set_prompt(format!("[E] {name}"));
            other_dist = other_dist.min(2.0);
            if pressed {
                ui.hub = Some(hub_ui::HubUiState::new(hub_ui::HubScreen::DogMenu));
            }
        }
        // V10 P3 RF: adopt a wounded stray dog found on the road (E, one dog food)
        if let (None, Some(d)) = (&npc, actors.dogs.as_mut())
            && rescue_free
            && let Some((lot, at)) = d
                .sim
                .stray_near(ppos, 2.5) // new: DECISIONS 2026-12-11 (stray adopt reach)
                .map(|s| (s.lot_id().to_string(), s.position()))
        {
            play_state.set_prompt("[E] Adopt the wounded dog (1 food)".into());
            other_dist = other_dist.min(glam::Vec2::new(at.x - ppos.x, at.z - ppos.z).length());
            if pressed {
                let day = play.clock.day;
                let text = match d.sim.adopt_stray(&lot, &mut play_state.inventory, day) {
                    Ok(_) => "The dog joins you".to_string(),
                    Err(e) => e,
                };
                play_state.show_toast(text);
                play_state.hotbar.on_inventory_changed(&play_state.inventory);
            }
        }
        if let (Some((_, role, _)), Some(d)) = (&npc, actors.dogs.as_mut())
            && role == "breeder"
        {
            dog_breeder_prompt(d, play_state, &play.clock, ppos, facing, pressed, &mut other_dist);
        } else if let Some((id, role, prompt)) = npc {
            camp_npc_prompt(
                id,
                role,
                prompt,
                input,
                play_state,
                &mut play.safe_house.shop_on_roof,
                actors,
                ui,
                ppos,
                pressed,
                &mut other_dist,
            );
        } else if let Some((town_key, keeper_pos, keeper_dist)) = shopkeeper {
            let shop_name = play_state
                .camp
                .gunsmith_config
                .towns
                .get(&town_key)
                .map_or("Gun Shop", |t| t.name.as_str());
            play_state.set_prompt(format!("[E] {shop_name}"));
            other_dist = other_dist.min(keeper_dist);
            if pressed {
                ui.gunsmith = Some(crate::gunsmith_play::GunsmithSession::new(
                    rotland_ui::gunsmith_ui::GunsmithTab::Buy,
                    game::ShopKind::Town { key: town_key },
                    Some(keeper_pos),
                ));
                ui.cursor_captured = false;
            }
        }

        // Ladder prompt: show when in reach of a rail, choosing the nearest interactable
        if let Some(prompt) = ladder_prompt(actors, world, ppos, other_dist) {
            play_state.set_prompt(prompt);
        }
        focus.other_dist = other_dist;
    }
    dealer_block(play, actors, world, ui, focus);
}
