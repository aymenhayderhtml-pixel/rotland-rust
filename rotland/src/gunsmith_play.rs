//! Gunsmith shop session, view-model construction, and action execution.

mod scenery;
#[cfg(test)]
pub use scenery::{DealerProp, dealer_figure_shapes, dealer_prop_place, dealer_props};
mod world;

pub use world::GunsmithWorld;

use std::fmt::Write as _;
use std::sync::OnceLock;

use game::{AttachSlot, AttachmentDef, AttachmentRegistry, ShopKind, WeaponDef};
use glam::Vec3;
use rotland_ui::gunsmith_ui::{
    GunsmithAction, GunsmithBuyItem, GunsmithFittedMod, GunsmithModOption, GunsmithRepairItem,
    GunsmithScreen, GunsmithSellItem, GunsmithSlot, GunsmithSlotState, GunsmithTab,
    GunsmithUpgradeWeapon, GunsmithView, GunsmithWeaponStats,
};

use crate::hud::{Hud, NotificationKind};
use crate::play::PlayState;

const DEFAULT_BASE_FOV: f32 = 75.0; // data: settings.json default fov

/// Active open gunsmith shop UI session.
pub struct GunsmithSession {
    pub screen: GunsmithScreen,
    pub kind: ShopKind,
    /// NPC world position when opened in-world (`None` for `--gunsmith*` dev flags).
    pub anchor: Option<Vec3>,
}

impl GunsmithSession {
    pub fn new(tab: GunsmithTab, kind: ShopKind, anchor: Option<Vec3>) -> Self {
        Self {
            screen: GunsmithScreen::new(tab),
            kind,
            anchor,
        }
    }
}

fn gun_feel_cfg() -> &'static game::gun_feel::GunFeelConfig {
    static CFG: OnceLock<game::gun_feel::GunFeelConfig> = OnceLock::new();
    CFG.get_or_init(|| game::gun_feel::GunFeelConfig::load().unwrap_or_default())
}

fn slot_to_ui(slot: AttachSlot) -> GunsmithSlot {
    match slot {
        AttachSlot::Optic => GunsmithSlot::Optic,
        AttachSlot::Muzzle => GunsmithSlot::Muzzle,
        AttachSlot::Magazine => GunsmithSlot::Magazine,
        AttachSlot::Grip => GunsmithSlot::Grip,
        AttachSlot::Stock => GunsmithSlot::Stock,
        AttachSlot::MeleeMod => GunsmithSlot::MeleeMod,
    }
}

fn weapon_stats(base: &WeaponDef, mods: &[String], reg: &AttachmentRegistry) -> GunsmithWeaponStats {
    let eff = game::effective_stats(base, mods, reg);
    let base_kick = gun_feel_cfg().get(&base.id).map_or(1.0, |g| g.kick_deg);
    let km = game::kick_mult(mods, &base.id, reg);
    GunsmithWeaponStats {
        damage: eff.damage,
        spread_deg: eff.spread_aim_deg,
        kick: base_kick * km,
        mag_size: eff.magazine_size,
        noise_radius: eff.noise_radius,
        zoom_x: eff
            .scope
            .as_ref()
            .map_or(1.0, |s| DEFAULT_BASE_FOV / s.fov.max(1.0)),
    }
}

fn format_mod_summary(att: &AttachmentDef) -> String {
    let mut out = String::new();
    let mut push = |args: std::fmt::Arguments<'_>| {
        if !out.is_empty() {
            out.push_str(" · ");
        }
        let _ = out.write_fmt(args);
    };
    let fx = &att.effects;
    if let Some(fov) = fx.scope_fov {
        push(format_args!("{:.1}x zoom", DEFAULT_BASE_FOV / fov.max(1.0)));
    }
    if (fx.spread_mult - 1.0).abs() > 1e-3 {
        push(format_args!("Spread x{:.2}", fx.spread_mult));
    }
    if (fx.kick_mult - 1.0).abs() > 1e-3 {
        push(format_args!("Kick x{:.2}", fx.kick_mult));
    }
    if (fx.noise_mult - 1.0).abs() > 1e-3 {
        push(format_args!("Noise x{:.2}", fx.noise_mult));
    }
    if fx.mag_bonus > 0.0 {
        push(format_args!("+{}% mag", (fx.mag_bonus * 100.0).round() as i32));
    }
    if (fx.reload_mult - 1.0).abs() > 1e-3 {
        push(format_args!("Reload x{:.2}", fx.reload_mult));
    }
    if (fx.hip_spread_mult - 1.0).abs() > 1e-3 {
        push(format_args!("Hip spread x{:.2}", fx.hip_spread_mult));
    }
    if fx.melee_damage > 0.0 {
        push(format_args!("+{} melee dmg", fx.melee_damage.round() as i32));
    }
    if fx.bleed_chance > 0.0 {
        push(format_args!("{}% bleed", (fx.bleed_chance * 100.0).round() as i32));
    }
    if (fx.swing_speed - 1.0).abs() > 1e-3 {
        push(format_args!("Swing x{:.2}", fx.swing_speed));
    }
    if fx.weapon_light {
        if !out.is_empty() {
            out.push_str(" · ");
        }
        out.push_str("Weapon light");
    }
    out
}

fn build_buy_items(kind: &ShopKind, play: &PlayState) -> Vec<GunsmithBuyItem> {
    let cfg = &play.camp.gunsmith_config;
    let stock = &play.camp.gunsmith;
    let Some(shop_stock) = stock.shop(kind) else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(shop_stock.order().len());
    for item_id in shop_stock.order() {
        let Some(def) = play.items.get(item_id) else { continue };
        let Some(entry) = cfg.price_entry(item_id) else { continue };
        let (locked_camp_tier, blocker_reason) =
            match game::buy_check(kind, stock, item_id, &play.inventory, cfg, &play.items) {
                Err(game::GunsmithError::TierLocked { required }) => (Some(required), None),
                Err(e @ (game::GunsmithError::BagFull | game::GunsmithError::TooHeavy)) => {
                    (None, Some(e.to_string()))
                }
                _ => (None, None),
            };
        let summary = if entry.pack_size > 1 {
            format!("Pack of {} · {}", entry.pack_size, def.description)
        } else if let Some(att) = play.attachments.get(item_id) {
            format_mod_summary(att)
        } else {
            def.description.clone()
        };
        out.push(GunsmithBuyItem {
            item_id: item_id.clone(),
            name: def.name.clone(),
            category: def.category.as_str().to_string(),
            price_scrap: entry.price,
            stock: shop_stock.qty(item_id),
            color_hex: def.color.clone(),
            locked_camp_tier,
            blocker_reason,
            summary,
        });
    }
    out
}

fn build_upgrade_slots(
    kind: &ShopKind,
    base_weapon: &WeaponDef,
    mods: &[String],
    play: &PlayState,
) -> [GunsmithSlotState; 6] {
    let cfg = &play.camp.gunsmith_config;
    let stock = &play.camp.gunsmith;
    let atts = &play.attachments;

    std::array::from_fn(|idx| {
        let attach_slot = AttachSlot::ALL[idx];
        let ui_slot = slot_to_ui(attach_slot);
        let mut sim_mods: Vec<String> = mods
            .iter()
            .filter(|m| atts.get(m).is_some_and(|d| d.slot != attach_slot))
            .cloned()
            .collect();

        let mut options = Vec::new();
        for att in atts.for_weapon(&base_weapon.id) {
            if att.slot != attach_slot {
                continue;
            }
            let owned_in_bag = play.inventory.has(&att.id, 1);
            let locked_reason = if owned_in_bag {
                None
            } else {
                match game::gunsmith::check_shop_offer(kind, stock, &att.id, cfg) {
                    Ok(()) => None,
                    Err(game::GunsmithError::TierLocked { required }) => {
                        Some(format!("Camp tier {required}"))
                    }
                    Err(e) => Some(e.to_string()),
                }
            };
            sim_mods.push(att.id.clone());
            let after_stats = weapon_stats(base_weapon, &sim_mods, atts);
            sim_mods.pop();
            options.push(GunsmithModOption {
                id: att.id.clone(),
                name: att.name.clone(),
                slot: ui_slot,
                price_scrap: game::gunsmith::fit_cost_for(&att.id, owned_in_bag, cfg, atts),
                owned_in_bag,
                locked_reason,
                after_stats,
                summary: format_mod_summary(att),
            });
        }
        let fitted_mod = mods
            .iter()
            .find_map(|m| atts.get(m).filter(|d| d.slot == attach_slot))
            .map(|d| GunsmithFittedMod {
                id: d.id.clone(),
                name: d.name.clone(),
                summary: format_mod_summary(d),
            });
        GunsmithSlotState {
            slot: ui_slot,
            supported: !options.is_empty(),
            fitted_mod,
            options,
        }
    })
}

/// Builds the UI snapshot for `GunsmithScreen`.
pub fn build_view(kind: &ShopKind, play: &PlayState) -> GunsmithView {
    let cfg = &play.camp.gunsmith_config;
    let bag = &play.inventory;
    let items = &play.items;
    let atts = &play.attachments;

    let shop_title = cfg.shop_name(kind);
    let subtitle = match kind {
        ShopKind::Camp { tier } => format!("Camp tier {tier} · Scrap metal trade"),
        ShopKind::Town { key } => cfg.towns.get(key).map(|t| t.flavour.clone()).unwrap_or_default(),
    };

    let buy_items = build_buy_items(kind, play);
    let mut sell_items = Vec::new();
    let mut repair_items = Vec::new();
    let mut upgrade_weapons = Vec::new();

    for (slot, stack_opt) in bag.slots().iter().enumerate() {
        let Some(stack) = stack_opt else { continue };
        let Some(def) = items.get(&stack.item_id) else { continue };
        let cond = stack.condition();

        if let Some(scrap_each) = game::sell_value(stack, 1, cfg, items) {
            sell_items.push(GunsmithSellItem {
                slot,
                item_id: stack.item_id.clone(),
                name: def.name.clone(),
                count: stack.count,
                scrap_each,
                condition: def.is_weapon().then_some(cond),
                mod_count: stack.mods.len(),
                color_hex: def.color.clone(),
            });
        }

        if def.is_weapon() && def.max_stack == 1 {
            repair_items.push(GunsmithRepairItem {
                slot,
                item_id: stack.item_id.clone(),
                name: def.name.clone(),
                condition: cond,
                is_broken: game::is_broken(cond),
                repair_cost_scrap: game::repair_cost(stack, cfg, items),
                color_hex: def.color.clone(),
            });
        }

        if def.is_weapon()
            && !def.weapon_id.is_empty()
            && let Some(base_weapon) = play.weapons.get(&def.weapon_id)
            && atts.for_weapon(&base_weapon.id).next().is_some()
        {
            upgrade_weapons.push(GunsmithUpgradeWeapon {
                slot,
                item_id: stack.item_id.clone(),
                name: def.name.clone(),
                condition: cond,
                color_hex: def.color.clone(),
                base_stats: weapon_stats(base_weapon, &stack.mods, atts),
                slots: build_upgrade_slots(kind, base_weapon, &stack.mods, play),
            });
        }
    }

    GunsmithView {
        shop_title,
        subtitle,
        scrap_count: bag.count(&cfg.scrap_item),
        buy_items,
        sell_items,
        repair_items,
        upgrade_weapons,
    }
}

fn attachment_name<'a>(atts: &'a AttachmentRegistry, id: &'a str) -> &'a str {
    atts.get(id).map_or(id, |d| d.name.as_str())
}

/// Applies one UI action against inventory and gunsmith stock. Returns status text (`None` on close).
pub fn apply_action(
    action: GunsmithAction,
    kind: &ShopKind,
    play: &mut PlayState,
    combat: Option<&mut crate::combat::Combat>,
    hud: &mut Hud,
) -> Option<String> {
    let items = play.items.clone();
    let cfg = &play.camp.gunsmith_config;
    let stock = &mut play.camp.gunsmith;
    let msg = match action {
        GunsmithAction::Close => return None,
        GunsmithAction::Buy { item_id, count } => {
            let mut bought_units = 0u32;
            let mut spent = 0u32;
            let mut err_msg = None;
            for _ in 0..count.max(1) {
                match game::gunsmith::buy(kind, stock, &item_id, &mut play.inventory, cfg, &items) {
                    Ok(res) => {
                        bought_units += res.count_added;
                        spent += res.scrap_spent;
                    }
                    Err(e) => {
                        err_msg = Some(e.to_string());
                        break;
                    }
                }
            }
            if bought_units > 0 {
                hud.on_pickup(&item_id, bought_units);
                let label = items.get(&item_id).map_or(item_id.as_str(), |d| d.name.as_str());
                format!("Bought {bought_units} {label} (-{spent} scrap)")
            } else {
                err_msg.unwrap_or_else(|| "Can't buy that".to_string())
            }
        }
        GunsmithAction::Sell { slot, count, .. } => {
            match game::sell_slot(slot, count, &mut play.inventory, cfg, &items) {
                Ok(res) => {
                    let label = items
                        .get(&res.item_id)
                        .map_or(res.item_id.as_str(), |d| d.name.as_str());
                    format!("Sold {} {label} (+{} scrap)", res.count_sold, res.scrap_gained)
                }
                Err(e) => e.to_string(),
            }
        }
        GunsmithAction::Repair { slot } => {
            match game::repair_slot(slot, &mut play.inventory, cfg, &items) {
                Ok(cost) => {
                    hud.notify("Weapon repaired", NotificationKind::Info);
                    format!("Repaired (-{cost} scrap)")
                }
                Err(e) => e.to_string(),
            }
        }
        GunsmithAction::RepairAll => {
            match game::repair_all(&mut play.inventory, cfg, &items) {
                Ok((n, total)) => {
                    hud.notify("Weapons repaired", NotificationKind::Info);
                    format!("Repaired {n} weapon(s) (-{total} scrap)")
                }
                Err(e) => e.to_string(),
            }
        }
        GunsmithAction::FitMod { weapon_slot, attachment_id } => {
            match game::fit_slot_at_shop(
                kind,
                stock,
                weapon_slot,
                &attachment_id,
                &mut play.inventory,
                cfg,
                &items,
                &play.attachments,
            ) {
                Ok(cost) => {
                    let name = attachment_name(&play.attachments, &attachment_id);
                    if cost > 0 {
                        format!("Fitted {name} (-{cost} scrap)")
                    } else {
                        format!("Fitted {name}")
                    }
                }
                Err(e) => e.to_string(),
            }
        }
        GunsmithAction::RemoveMod { weapon_slot, attachment_id } => {
            match game::remove_mod_slot(weapon_slot, &attachment_id, &mut play.inventory, &items) {
                Ok(()) => format!("Removed {}", attachment_name(&play.attachments, &attachment_id)),
                Err(e) => e.to_string(),
            }
        }
    };
    play.hotbar.on_inventory_changed(&play.inventory);
    play.refresh_equipped_stats(combat);
    Some(msg)
}
