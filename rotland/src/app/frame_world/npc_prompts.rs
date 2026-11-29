//! Dog, camp person, shopkeeper and ladder prompts for one frame.

use engine::Input;

use super::super::state::{ActorsState, PlaySide, UiState, WorldState};
use super::focus::Focus;
use crate::{camp_ui, hub_ui};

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
        if let (Some((_, role, _)), Some(d)) = (&npc, actors.dogs.as_mut())
            && role == "breeder"
        {
            // The breeder sells puppies (Godot DogBreeder)
            let price = d.sim.config.price;
            play_state.set_prompt(if d.sim.has_dog() {
                "[E] Dog breeder (you already have a dog)".into()
            } else {
                format!("[E] Buy a puppy (${price})")
            });
            other_dist = other_dist.min(2.0);
            if pressed {
                let now = (play.clock.day as f64 - 1.0) * 24.0 + play.clock.hour as f64;
                let text = match d.sim.buy_from_breeder(
                    &mut play_state.camp.wallet,
                    ppos + facing * 1.5,
                    play.clock.day,
                    now,
                ) {
                    Ok(_) => "You bought a puppy. Press E on it for its menu, G to make it stay"
                        .to_string(),
                    Err(e) => e,
                };
                play_state.show_toast(text);
            }
        } else if let Some((id, role, mut prompt)) = npc {
            if role == "gunsmith" {
                play_state.set_prompt(prompt);
                let npc_d = actors
                    .camp_npcs
                    .as_ref()
                    .and_then(|c| {
                        c.director
                            .fixed_npcs()
                            .iter()
                            .find(|n| n.id == id)
                            .map(|n| n.position.distance(ppos))
                    })
                    .unwrap_or(2.5);
                other_dist = other_dist.min(npc_d);
                if pressed {
                    let tier = play_state.camp.upgrades.level(game::UpgradeLine::Gunsmith);
                    let anchor = actors.camp_npcs.as_ref().and_then(|c| {
                        c.director
                            .fixed_npcs()
                            .iter()
                            .find(|n| n.id == id)
                            .map(|n| n.position)
                    });
                    ui.gunsmith = Some(crate::gunsmith_play::GunsmithSession::new(
                        rotland_ui::gunsmith_ui::GunsmithTab::Buy,
                        game::ShopKind::Camp { tier },
                        anchor,
                    ));
                    ui.cursor_captured = false;
                }
            } else {
                let mut screen = match role.as_str() {
                    "trader" => Some(camp_ui::CampScreen::Shop),
                    "banker" => Some(camp_ui::CampScreen::Bank),
                    r if r.starts_with("bounty") => Some(camp_ui::CampScreen::Bounties),
                    "board" | "camp_board" | "upgrades" => Some(camp_ui::CampScreen::Upgrades),
                    "guild" => Some(camp_ui::CampScreen::Guild),
                    _ => None,
                };
                if role == "trader" {
                    prompt = "[E] Trader   [B] Camp Board".to_string();
                    if input.pressed(winit::keyboard::KeyCode::KeyB) && !ui.screen_open() {
                        screen = Some(camp_ui::CampScreen::Upgrades);
                        ui.camp_ui = Some(camp_ui::CampUiState::new(camp_ui::CampScreen::Upgrades));
                    }
                }
                play_state.set_prompt(prompt);
                let npc_d = actors.camp_npcs.as_ref().and_then(|c| {
                    c.director.fixed_npcs().iter().find(|n| n.id == id).map(|n| n.position.distance(ppos))
                        .or_else(|| c.director.residents().iter().find(|r| r.id == id).map(|r| r.position.distance(ppos)))
                }).unwrap_or(2.5);
                other_dist = other_dist.min(npc_d);
                if let (true, Some(s)) = (pressed, screen) {
                    ui.camp_ui = Some(camp_ui::CampUiState::new(s));
                    play.safe_house.shop_on_roof = false; // the camp's own trader (R44-05)
                }
            }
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
        let empty_rails = [];
        let rails = world
            .streamer
            .as_ref()
            .map(|s| s.ladders.as_slice())
            .unwrap_or(&empty_rails);
        if let Some((ladder_end, ladder_dist)) =
            game::nearest_ladder_end(ppos, rails, actors.climb.is_active())
            && ladder_dist < other_dist
        {
            play_state.set_prompt(ladder_end.prompt().to_string());
        }
        focus.other_dist = other_dist;
    }
}
