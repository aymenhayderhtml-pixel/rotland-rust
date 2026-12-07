//! F1 debug overlays for zombie views, mega-herd routes, and navigation paths.

use std::sync::Arc;

use glam::Vec3;
use world::WorldGenerator;

use super::super::state::{ActorsState, PlaySide};
use crate::dev_panel::DevPanelState;
use crate::nav_play::NavPlay;

/// Updates zombie and navigation debug snapshots when their F1 overlays are active.
pub(super) fn update_debug_views(
    dev_panel: &DevPanelState,
    camera_pos: Vec3,
    actors: &ActorsState,
    play: &PlaySide,
    world_gen: Option<&Arc<WorldGenerator>>,
    nav: &mut NavPlay,
    zombie_views: &mut crate::zombies::debug_views::ZombieViews,
    nav_debug: &mut game::nav::NavDebugSnapshot,
) {
    // R78: F1 zombie views, filled only while one is on
    let flags = crate::zombies::debug_views::ViewFlags {
        colliders: dev_panel.zombie_colliders,
        flow: dev_panel.zombie_flow,
        lod: dev_panel.zombie_lod,
        influence: dev_panel.zombie_influence,
        herd_routes: dev_panel.zombie_herd_routes,
        tactics: dev_panel.zombie_tactics,
    };
    match actors.zombies.as_ref() {
        Some(z) if flags.any() => z.fill_debug_views(actors.player, flags, 0.35, zombie_views),
        _ => zombie_views.clear(),
    }
    if dev_panel.zombie_herd_routes
        && let Some(play_state) = play.play.as_ref()
    {
        let (routes, markers) = play_state
            .mega_herds
            .debug_overlay(camera_pos, world_gen.map(Arc::as_ref));
        zombie_views.herd_routes = routes;
        zombie_views.herd_markers = markers;
    }
    if dev_panel.nav_paths {
        nav.fill_debug_snapshot(actors, play.companions.as_ref(), nav_debug);
    } else {
        *nav_debug = Default::default();
    }
}
