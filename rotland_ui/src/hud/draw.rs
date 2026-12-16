use engine::egui::{self, pos2, Align2, Color32, FontId};

use super::{
    layout, ammo, boat_motor, boosts, chase_meter, clock, comfort, compass, crosshair, damage, death, downed, events, fps, hotbar, key_bar,
    fatigue, medical, notification, pickup, region_banner, safe_zone, scope, stealth, text, vehicle, vitals, warmth, weight, world_event, HudConfig, HudState, IconCache,
};

/// Draws the HUD overlay using egui painter with explicit IconCache.
pub fn draw_hud(ctx: &egui::Context, s: &HudState, icons: &mut IconCache) {
    egui::Area::new(egui::Id::unique("rotland_hud"))
        .fixed_pos(pos2(0.0, 0.0))
        .interactable(false)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let painter = ui.painter();
            let screen = ctx.content_rect();
            let scale = game::hud_math::hud_scale(screen.height());
            let time = ctx.input(|i| i.time);
            let config = HudConfig::load_default();
            layout::begin_frame(screen);

            draw_top_overlays(painter, &screen, s, scale);
            draw_vitals_and_bars(painter, &screen, s, time, scale, &config);
            draw_bottom_bar(painter, ctx, &screen, s, icons, time, scale);
            draw_message_toast(painter, &screen, s, scale);
            draw_queue_overlays(painter, ctx, &screen, s, icons, (time, scale), &config);
            draw_combat_overlays(painter, &screen, s, time, scale, &config);
        });
}

/// Scope, FPS, clock, compass, safe zone, region banner and crosshair.
fn draw_top_overlays(painter: &egui::Painter, screen: &egui::Rect, s: &HudState, scale: f32) {
    // 1. Rifle scope overlay when aiming scoped weapon (underlay)
    if s.scoped && !s.dead {
        scope::draw_scope_overlay(painter, screen);
    }

    // 2. FPS counter (below reserved 180px top-left minimap box, #7)
    if s.fps > 0.0 {
        fps::draw_fps(painter, screen, s.fps, scale);
    }

    // 3. Clock "Day N · HH:MM · Season" top right
    clock::draw_clock(painter, screen, s.hour, s.day, s.season.as_deref(), scale);

    // 4. Compass strip top centre (with camp indicator, waypoint diamond, and custom pins)
    if !s.hub_open {
        compass::draw_compass(
            painter,
            screen,
            s.heading_yaw,
            s.in_safe_zone,
            s.camp.as_ref(),
            s.waypoint.as_ref(),
            &s.pins,
            scale,
        );
    }

    // 5. "Safe zone" label below compass when inside settlement
    safe_zone::draw_safe_zone(painter, screen, s.in_safe_zone, scale);
    if let Some(warning) = &s.mega_herd_warning
        && !s.dead
    {
        text::draw_outline_text(
            painter,
            pos2(screen.center().x, screen.min.y + 98.0 * scale),
            Align2::CENTER_TOP,
            warning,
            FontId::proportional(19.0 * scale),
            Color32::from_rgb(255, 130, 60),
        );
    }
    region_banner::draw_region_banner(painter, screen, s.region_banner.as_ref(), scale);
    world_event::draw_world_event_banner(painter, screen, s.world_event.as_ref(), scale);

    // 6. Crosshair in screen center (hidden when holding melee, scoped, driving, downed, or dead)
    if s.vehicle.is_none()
        && s.downed.is_none()
        && game::hud_math::is_crosshair_visible(s.dead, s.scoped, s.held)
    {
        crosshair::draw_crosshair(painter, screen.center(), scale);
    }
}

/// Vitals, needs, warmth, boosts, dog and horse strips.
fn draw_vitals_and_bars(
    painter: &egui::Painter,
    screen: &egui::Rect,
    s: &HudState,
    time: f64,
    scale: f32,
    config: &HudConfig,
) {
    // 7. Vital bars (Health & Stamina) bottom left (polished with rounded ends, darker back, recent damage trail, low pulse)
    vitals::draw_vital_bars_polished(
        painter,
        screen,
        s.health,
        s.max_health,
        s.stamina,
        s.max_stamina,
        s.vitals_trail.as_ref(),
        time,
        scale,
        config,
    );

    // 8. Need bars (Food & Water) above health (polished with rounded ends, darker back, recent damage trail, low pulse)
    vitals::draw_need_bars_polished(
        painter,
        screen,
        time,
        s.food,
        s.water,
        s.vitals_trail.as_ref(),
        scale,
        config,
    );

    // 8a. Fatigue bar under food and water (V10 W8 S7)
    fatigue::draw_fatigue_bar(painter, screen, s.fatigue, scale);

    // 8b. Body warmth bar (R32-05)
    warmth::draw_warmth_bar(painter, screen, time, s.warmth.as_ref(), scale, config);

    // 8c. Active boosts and night-vision battery (R41-09)
    boosts::draw_boosts(painter, screen, s.boosts.as_ref(), scale, config);

    // 8c2. Comfort at camp and the Rested buff timer (V10 S4)
    comfort::draw_comfort(painter, screen, s.comfort.as_ref(), scale);

    // 8d. Stealth eye with the visibility value and the noise rings (V10 C1)
    stealth::draw_stealth(painter, screen, s.stealth.as_ref(), time, scale);

    // 8d2. Night chase bar with 4 pips (V10 W6 Z6)
    chase_meter::draw_chase_meter(painter, screen, s.chase_meter.as_ref(), scale);

    // 8e. Medical condition chips: bleeding, fracture, infection, food poisoning (V10 S1)
    medical::draw_medical_row(painter, screen, s.medical.as_ref(), scale, config);

    // 8f. Carry weight line while over the limit (V10 S5)
    weight::draw_weight(painter, screen, s.weight.as_ref(), scale);

    // 9. Pet Dog HUD strip above needs
    vitals::draw_dog_hud(painter, screen, time, s.dog.as_ref(), scale);
    // 9b. The tamed horse's strip (R51-06b)
    super::horse::draw_tamed_horse(painter, screen, s.tamed_horse.as_ref(), scale);
}

/// Hotbar, ammo/vehicle dashboard and the key help strip.
fn draw_bottom_bar(
    painter: &egui::Painter,
    ctx: &egui::Context,
    screen: &egui::Rect,
    s: &HudState,
    icons: &mut IconCache,
    time: f64,
    scale: f32,
) {
    // 10. Hotbar bottom centre with item icon pictures, counts, and weapon condition bars
    hotbar::draw_hotbar(
        painter,
        ctx,
        screen,
        &s.hotbar,
        s.hotbar_item_ids.as_deref(),
        s.hotbar_conditions.as_deref(),
        icons,
        scale,
    );

    // 11. Ammo readout bottom right (with dynamic key prompt), or the driving dashboard
    if let Some(info) = &s.vehicle {
        if !s.dead {
            vehicle::draw_vehicle_hud(painter, screen, time, info, scale);
        }
    } else if let Some(motor) = &s.motor_boat {
        if !s.dead {
            boat_motor::draw_motor_hud(painter, screen, time, motor, scale);
        }
    } else {
        ammo::draw_ammo(painter, screen, s.ammo, &s.key_labels.attack, scale);
    }

    // 12. Key help strip bottom right: above the driving card (or motor card) when one is shown
    let key_lift = if s.vehicle.is_some() {
        172.0
    } else if s.motor_boat.is_some() {
        220.0
    } else {
        106.0
    };
    key_bar::draw_key_bar(painter, screen, s.key_labels.key_help.as_deref(), key_lift, scale);
}

/// Centre toast and the wild horse trust bar.
fn draw_message_toast(painter: &egui::Painter, screen: &egui::Rect, s: &HudState, scale: f32) {
    // 13. Centered toast/message if active
    if let Some(msg) = &s.message
        && !s.dead
        && s.downed.is_none()
    {
        // Above the player's head, so the prompt does not sit on the character
        let at = pos2(screen.center().x, screen.center().y - 130.0 * scale);
        let font = FontId::proportional(18.0 * scale);
        layout::note("message", text::text_rect(painter, at, Align2::CENTER_CENTER, msg, font.clone()));
        text::draw_outline_text(painter, at, Align2::CENTER_CENTER, msg, font, Color32::WHITE);
    }

    // 13b. Trust bar of the wild horse near the player, under the centre prompt (R51-06b)
    super::horse::draw_horse_trust(painter, screen, s.horse_trust.as_ref(), scale);
}

/// Event notifications and pickup popups.
fn draw_queue_overlays(
    painter: &egui::Painter,
    ctx: &egui::Context,
    screen: &egui::Rect,
    s: &HudState,
    icons: &mut IconCache,
    timing: (f64, f32),
    config: &HudConfig,
) {
    let (time, scale) = timing;
    // 14. Event notifications queue top-center under compass
    if let Some(notifs) = &s.notifications
        && !notifs.is_empty()
        && !s.dead
    {
        notification::draw_notifications(painter, screen, notifs, time, scale, config);
    }

    // 15. Pickup popups stacked above hotbar on the right
    if let Some(popups) = &s.pickup_popups
        && !popups.is_empty()
        && !s.dead
    {
        pickup::draw_pickup_popups(painter, ctx, screen, popups, icons, time, scale, config);
    }
}

/// Damage arcs, horde arrows, and the downed/death overlay.
fn draw_combat_overlays(
    painter: &egui::Painter,
    screen: &egui::Rect,
    s: &HudState,
    time: f64,
    scale: f32,
    config: &HudConfig,
) {
    // 16. Damage direction indicators (red arcs on screen edge pointing to attackers)
    if let Some(indicators) = &s.damage_indicators
        && !indicators.is_empty()
        && !s.dead
    {
        let ppos = s.player_pos.unwrap_or(glam::Vec3::ZERO);
        damage::draw_damage_indicators(painter, screen, indicators, ppos, s.heading_yaw, time, scale, config);
    }

    // 17. Horde near direction arrows
    if let Some(horde_arrows) = &s.horde_indicators
        && !horde_arrows.is_empty()
        && !s.dead
    {
        let ppos = s.player_pos.unwrap_or(glam::Vec3::ZERO);
        events::draw_horde_arrows(painter, screen, horde_arrows, ppos, s.heading_yaw, time, scale, config);
    }

    // 18. Downed bar when knocked down, or death overlay when dead
    if s.dead {
        death::draw_death_overlay(painter, screen, s.message.as_deref(), scale);
    } else if let Some(info) = &s.downed {
        downed::draw_downed_bar(painter, screen, info, scale);
    }
}
