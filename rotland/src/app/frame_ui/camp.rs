//! Camp screens drawn over the game: the camp shop and bank, upgrades, the doctor and mechanic, the
//! guild hand-in and the rooftop shop.

use engine::egui;

use super::super::state::{ActorsState, PlaySide, UiState, WorldState};
use super::job_view;
use crate::{camp_ui, hud};

/// Camp screens over the game (not over the main menu). The rooftop shop (R44-05) sells from its own stock.
pub(super) fn camp_screens(
    ctx: &egui::Context,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    on_main: bool,
) {
    // Camp screens over the game (not over the main menu)
    // The rooftop shop (R44-05) shows and sells from its own stock
    let roof_shop = play.safe_house.shop_on_roof;
    let roof_stock = play.safe_house.rooftop_stock.as_ref().filter(|_| roof_shop);
    if let (Some(play_state), false) = (play.play.as_mut(), on_main) {
        let dead = actors.combat.as_ref().is_some_and(|c| c.is_dead());
        // Live board: deliver progress follows the bag
        play_state.camp.bounties.sync_bag_progress(&|id| play_state.inventory.count(id));
        let action = {
            let view = camp_ui::CampView {
                wallet: Some(&play_state.camp.wallet),
                inventory: Some(&play_state.inventory),
                bank: Some(&play_state.camp.bank),
                trader_stock: Some(roof_stock.unwrap_or(&play_state.camp.trader)),
                crafting: Some(&play_state.camp.crafting),
                recipe_registry: Some(&play_state.camp.recipes),
                bounty_manager: Some(&play_state.camp.bounties),
                item_registry: Some(&play_state.items),
                economy_config: Some(&play_state.camp.economy),
                upgrades: play_state.camp.upgrades_view(&play_state.inventory, &play_state.items),
                recipe_tier: play_state.camp.effects().recipe_tier,
                near_lit_campfire: play_state.camp.campfires.near_campfire(actors.player),
                player_pos: actors.player,
                is_dead: dead,
                guild: Some(play_state.camp.guild.manager()),
                // The rooftop shop has its own stock list, so the camp slot cap does not apply
                trader_visible: if roof_shop { 0 } else { play_state.camp.effects().trader_slots as usize },
                distress: job_view::distress_info(
                    &play_state.camp.distress,
                    play_state.camp.distress_config.max_accepted,
                ),
            };
            match ui.camp_ui.as_mut() {
                Some(state) => camp_ui::draw(ctx, state.screen(), state, &view),
                None => None,
            }
        };
        match action {
            Some(camp_ui::CampAction::Close) => ui.camp_ui = None,
            Some(camp_ui::CampAction::DoctorHeal) => {
                let eff = play_state.camp.effects();
                let cost = eff.doctor_heal_cash;
                if play_state.camp.wallet.try_spend(cost) {
                    if let Some(c) = actors.combat.as_mut() {
                        c.health.heal(c.health.max());
                    }
                    if let Some(state) = ui.camp_ui.as_mut() {
                        state.set_status(format!("Doctor: Healed to full health (-${cost})"));
                    }
                } else if let Some(state) = ui.camp_ui.as_mut() {
                    state.set_status(format!("Doctor: Not enough cash (${cost} needed)"));
                }
            }
            Some(camp_ui::CampAction::MechanicRepair) => {
                let eff = play_state.camp.effects();
                let cost = eff.mechanic_repair_cash;
                if play_state.camp.wallet.dollars() >= cost {
                    let mut repaired = false;
                    if let Some(cars) = actors.cars.as_mut() {
                        for car in cars.live_cars_mut() {
                            if car.condition.fraction() < 1.0 {
                                car.condition.repair(eff.mechanic_repair_amount);
                                repaired = true;
                            }
                        }
                    }
                    if repaired {
                        play_state.camp.wallet.try_spend(cost);
                        if let Some(state) = ui.camp_ui.as_mut() {
                            state.set_status(format!("Mechanic: Car repaired (-${cost})"));
                        }
                    } else if let Some(state) = ui.camp_ui.as_mut() {
                        state.set_status("Mechanic: No damaged car found");
                    }
                } else if let Some(state) = ui.camp_ui.as_mut() {
                    state.set_status(format!("Mechanic: Not enough cash (${cost} needed)"));
                }
            }
            Some(camp_ui::CampAction::Guild(camp_ui::GuildCampAction::HandIn { task_id })) => {
                let guild_pos = super::super::frame_team::camp_point(world.world_gen.as_deref());
                let status = match (play.guild_hooks.as_mut(), guild_pos) {
                    (Some(hooks), Some(at)) => {
                        let (text, events) = super::super::frame_guild::hand_in(
                            hooks,
                            play_state.camp.guild.manager_mut(),
                            &mut play_state.inventory,
                            at,
                            actors.player,
                            &task_id,
                        );
                        play_state.hotbar.on_inventory_changed(&play_state.inventory);
                        super::super::frame_guild::announce(&events, &mut ui.hud);
                        play.guild_panel.request_refresh();
                        text
                    }
                    _ => "The guild is not open for hand-ins".into(),
                };
                if let Some(state) = ui.camp_ui.as_mut() {
                    state.set_status(status);
                }
            }
            Some(a) => {
                let buy_info = match &a {
                    camp_ui::CampAction::Buy { item, count } => Some((item.clone(), *count)),
                    _ => None,
                };
                let is_turn_in = matches!(&a, camp_ui::CampAction::TurnIn { .. });
                let items = play_state.items.clone();
                let roof_buy = match &a {
                    camp_ui::CampAction::Buy { item, count } if roof_shop => Some((item.clone(), *count)),
                    _ => None,
                };
                let status = if let Some((item, count)) = roof_buy {
                    let buy_rate = play_state.camp.economy.buy_rate;
                    play.safe_house.buy_on_roof(
                        &mut play_state.camp.wallet,
                        &mut play_state.inventory,
                        &item,
                        count,
                        buy_rate,
                        &items,
                    )
                } else {
                    play_state.camp.apply(a, &mut play_state.inventory, &items, dead)
                };
                play_state.hotbar.on_inventory_changed(&play_state.inventory);
                if let Some(s) = &status {
                    if is_turn_in && s.starts_with("Bounty completed:") {
                        ui.hud.notify("Bounty complete", hud::NotificationKind::Info);
                    }
                    if let Some((item, _)) = buy_info
                        && let Some(rest) = s.strip_prefix("Bought ")
                        && let Some(n_str) = rest.split_whitespace().next()
                        && let Ok(got) = n_str.parse::<u32>()
                        && got > 0
                    {
                        ui.hud.on_pickup(&item, got);
                    }
                }
                if let (Some(s), Some(state)) = (status, ui.camp_ui.as_mut()) {
                    state.set_status(s);
                }
            }
            None => {}
        }
    }
}
