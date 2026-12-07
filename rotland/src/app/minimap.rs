//! Round north-up HUD mini-map: visibility gating, marker gathering, and overlay rendering.

use engine::egui::{self, pos2};
use game::MapMarker;
use glam::Vec2;

use super::frame_ui::job_view;
use crate::app::state::{ActorsState, UiState, WorldState};
use crate::play::PlayState;

pub use super::minimap_cache::MinimapState;
use super::minimap_noise::MinimapRings;

mod overlay;

const CIRCLE_SEGMENTS: usize = 48;
const CAMP_GATE_HALF_METRES: f32 = 3.2;

/// Top-level frame helper called once per frame from `frame_ui::draw_ui`.
/// Automatically hides the mini-map whenever settings disable it or menus/hub/camp/death are open.
pub fn draw_minimap_hud(
    ctx: &egui::Context,
    world: &WorldState,
    actors: &ActorsState,
    play_state: &PlayState,
    ui: &mut UiState,
) {
    let show_minimap = ui.menus.as_ref().is_none_or(|m| m.settings.show_minimap);
    let menu_open = ui.menus.as_ref().is_some_and(|m| m.is_open());
    let screen_open = ui.hub.is_some() || ui.camp_ui.is_some();
    let dead = actors.combat.as_ref().is_some_and(|c| c.is_dead());
    if !show_minimap || menu_open || screen_open || dead {
        return;
    }

    let Some(player) = actors.player_ctrl.as_ref() else {
        return;
    };
    let player_xz = Vec2::new(player.position.x, player.position.z);
    let player_yaw = player.yaw;
    // Job pins (R60-07). The notices belong to the map screen, which is not wired yet.
    let (job_pins, _job_notices) = job_view::job_pins(play_state, world, player_xz);

    ui.minimap.camp_sites_scratch.clear();
    ui.minimap.camps_scratch.clear();
    if let Some(generator) = world.world_gen.as_ref() {
        let half_size = generator.config().safe_zone_half;
        for s in generator.settlements() {
            let center = Vec2::new(s.center.x, s.center.z);
            ui.minimap.camps_scratch.push(center);
            ui.minimap.camp_sites_scratch.push(game::MinimapCampSite {
                center,
                yaw: s.yaw,
                half_size,
                gate_half: CAMP_GATE_HALF_METRES,
            });
        }
        ui.minimap
            .ensure_terrain_texture(ctx, generator, &play_state.map.explore, player_xz);
    }

    ui.minimap.zombies_scratch.clear();
    if ui.minimap.config.show_zombies
        && let Some(zombies) = actors.zombies.as_ref()
    {
        for z in &zombies.list {
            if !z.health.is_dead() {
                ui.minimap
                    .zombies_scratch
                    .push(Vec2::new(z.position.x, z.position.z));
            }
        }
    }

    let boat_marks = actors.boats.as_ref().map(|b| b.map_marks()).unwrap_or_default();
    let horse_mark = actors.horses.as_ref().and_then(|v| crate::horse_care_play::horse_map_mark(&v.sim));
    let mega_herd_marks = play_state.mega_herds.nearby_map_markers(player_xz);
    let shapes = MinimapShapes {
        horse: horse_mark,
        city: world.world_gen.as_ref().and_then(|g| g.city()),
        lake: world.world_gen.as_ref().and_then(|g| g.lake()),
        metro: world.world_gen.as_ref().and_then(|g| g.metro_layout()),
        boats: &boat_marks,
        job_pins: &job_pins,
        noise_rings: &actors.noise_rings,
        mega_herds: &mega_herd_marks,
    };

    draw_minimap_overlay(
        ctx,
        &ui.minimap,
        &play_state.map,
        play_state.camp.bounties.active(),
        shapes,
        player_xz,
        player_yaw,
    );
}

/// The map shapes the mini-map draws: Ashford's city and lake, and New Halden's layout.
#[derive(Clone, Copy)]
struct MinimapShapes<'a> {
    city: Option<&'a world::CityLayout>,
    lake: Option<&'a world::LakeLayout>,
    metro: Option<&'a world::metro::MetroLayout>,
    /// Rowing boats: (x, z) position and yaw (R49-06a).
    boats: &'a [(Vec2, f32)],
    /// The owned horse: (x, z) position and yaw (R52-08). Drawn even out of the loaded chunks.
    horse: Option<(Vec2, f32)>,
    /// Pins of accepted jobs (R60-07).
    job_pins: &'a [MapMarker],
    /// Gun, car and scream noise rings (R61-10).
    noise_rings: &'a MinimapRings,
    /// R80: nearby wandering mega-herd centres `(world_xz, label)`.
    mega_herds: &'a [(Vec2, String)],
}

fn draw_minimap_overlay(
    ctx: &egui::Context,
    state: &MinimapState,
    map: &game::MapState,
    bounties: &[game::BountyDef],
    shapes: MinimapShapes<'_>,
    player_xz: Vec2,
    yaw: f32,
) {
    let MinimapShapes { city, lake, metro, boats, horse, job_pins, noise_rings, mega_herds } = shapes;
    egui::Area::new(egui::Id::unique("rotland_minimap_hud"))
        .fixed_pos(pos2(0.0, 0.0))
        .interactable(false)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let painter = ui.painter();
            let screen = ctx.content_rect();
            let scale = game::hud_math::hud_scale(screen.height());
            let (centre_v, radius) = game::minimap_circle(
                Vec2::new(screen.width(), screen.height()),
                scale,
                &state.config,
            );
            let centre = pos2(screen.min.x + centre_v.x, screen.min.y + centre_v.y);
            let cfg = &state.config;
            let bg_alpha = (cfg.opacity * 230.0).round().clamp(0.0, 255.0) as u8;
            let disk_r = (radius - cfg.border_width_px * scale * 0.5).max(1.0);
            painter.circle_filled(
                centre,
                radius,
                egui::Color32::from_rgba_unmultiplied(18, 18, 20, bg_alpha),
            );
            let c = overlay::OverlayCtx { painter, centre, radius, disk_r, scale, cfg, state, player_xz, yaw };
            overlay::terrain(&c);
            overlay::camp_outlines(&c);
            overlay::streets(&c, city, metro);
            overlay::lake(&c, lake, boats);
            overlay::noise(&c, noise_rings);
            overlay::markers(&c, map, bounties, job_pins, mega_herds);
            overlay::player_and_frame(&c, horse);
        });
}
