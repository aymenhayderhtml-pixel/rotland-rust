//! In-game F1 developer overlay state, read-only frame view, and per-frame coordinator.

pub mod actions;
pub mod boat_spots;
pub mod draw;
pub mod horse_spots;
pub mod light_radii;
pub mod nav_view;
pub mod zombie_views;
pub mod metro_spots;

pub use actions::{apply_dev_actions, maintain_god_mode};
pub use draw::draw_dev_panel;

use std::sync::OnceLock;

use engine::egui;
use game::dev_panel::{
    dev_adjacent_poi_spot, FpsHistory, DEV_ALL_ITEM_IDS, DEV_DEFAULT_POI_OFFSET,
    DEV_POI_APPROACH_BUFFER, DEV_ZOMBIE_TYPES,
};
use glam::{IVec2, Vec3};
use world::WorldGenerator;

use crate::app::state::{ActorsState, PlaySide, RenderState, SessionState, WorldState};

/// Milliseconds per second used to convert frame delta dt to ms.
const MS_PER_SECOND: f32 = 1000.0; // new: DECISIONS 2026-11-20

/// Interval in seconds between FPS/ms text display updates (at most 4 times per second).
const STATS_UPDATE_INTERVAL: f32 = 0.25;

/// Default quantity for the item spawner stepper.
const DEFAULT_GIVE_COUNT: u32 = 1; // new: DECISIONS 2026-11-20

/// Chunk radius scanned around the player when falling back to WorldGenerator::chunk_contents.
const POI_SEARCH_CHUNK_RADIUS: i32 = 4; // new: DECISIONS 2026-11-20

/// Persistent state for the F1 developer overlay.
#[derive(Clone, Debug)]
pub struct DevPanelState {
    pub open: bool,
    pub history: FpsHistory,
    pub custom_x: String,
    pub custom_z: String,
    pub selected_zombie_type: String,
    pub item_search: String,
    pub give_count: u32,
    pub god_mode: bool,
    pub status_msg: Option<String>,
    /// Free-fly camera (R73): the checkbox, the pose while it is on, and the copy button.
    pub fly_wanted: bool,
    /// R76: draw a ring for each small light (campfire, street lamp, burning car) over the 3D frame.
    pub light_radii: bool,
    /// R78: F1 zombie views (off by default): body circles, flow arrows, LOD colours.
    pub zombie_colliders: bool,
    pub zombie_flow: bool,
    pub zombie_lod: bool,
    /// R79: influence maps (scent blue, noise yellow, kill zones red) as coloured cells.
    pub zombie_influence: bool,
    /// R80: wandering mega-herd routes and positions (off by default).
    pub zombie_herd_routes: bool,
    /// R83: attacker target walls, flanking routes, weak-wall marker, and pile spots (off by default).
    pub zombie_tactics: bool,
    /// R84: list doors, windows and barricades near the player with health and boards (off by default).
    pub object_health: bool,
    /// R90: navmesh boundary outlines and active dog/companion/survivor path lines (off by default).
    pub nav_paths: bool,
    pub fly: Option<crate::free_fly::FlyPose>,
    pub copy_wanted: bool,
    /// Free-fly tuning from `data/free_fly.json`.
    pub fly_cfg: crate::free_fly::FlyConfig,
    /// F6 was pressed: the render step runs the hot reload (it needs the GPU).
    pub reload_wanted: bool,
    pub data_store: crate::hot_reload::DataStore,
    pub stats_timer: f32,
    pub shown_fps: f32,
    pub shown_ms: f32,
    pub wants_keyboard_input: bool,
    cached_poi_chunk: Option<IVec2>,
    cached_poi: Option<(String, Vec3)>,
    /// After a teleport: hold the player here until the ground collider below has loaded.
    pub(crate) landing: Option<Vec3>,
    /// True when the landing keeps the given Y (roof or underground pose) instead of snapping to ground.
    pub(crate) landing_keep_y: bool,
    /// New Halden buttons, built once from the loaded world (None until the world exists).
    pub(crate) metro_spots: Option<Vec<metro_spots::NewHaldenSpot>>,
    /// Horse buttons, built once the world exists (the herd search is too slow to redo each frame).
    pub(crate) horse_spots: Option<Vec<horse_spots::HorseSpot>>,
}

impl Default for DevPanelState {
    fn default() -> Self {
        Self::new()
    }
}

impl DevPanelState {
    /// Creates a closed developer panel with default selections.
    pub fn new() -> Self {
        Self {
            open: false,
            history: FpsHistory::new(),
            custom_x: String::new(),
            custom_z: String::new(),
            selected_zombie_type: DEV_ZOMBIE_TYPES[0].to_string(),
            item_search: String::new(),
            give_count: DEFAULT_GIVE_COUNT,
            god_mode: false,
            status_msg: None,
            fly_wanted: false,
            light_radii: false,
            zombie_colliders: false,
            zombie_flow: false,
            zombie_lod: false,
            zombie_influence: false,
            zombie_herd_routes: false,
            zombie_tactics: false,
            object_health: false,
            nav_paths: false,
            fly: None,
            copy_wanted: false,
            fly_cfg: crate::free_fly::FlyConfig::load(),
            reload_wanted: false,
            data_store: crate::hot_reload::DataStore::default(),
            stats_timer: STATS_UPDATE_INTERVAL,
            shown_fps: 0.0,
            shown_ms: 0.0,
            wants_keyboard_input: false,
            cached_poi_chunk: None,
            cached_poi: None,
            landing: None,
            landing_keep_y: false,
            metro_spots: None,
            horse_spots: None,
        }
    }
}

/// Read-only snapshot gathered each frame for rendering the developer overlay.
pub struct DevPanelView<'a> {
    pub player_pos: Vec3,
    pub player_yaw: f32,
    pub shown_fps: f32,
    pub shown_ms: f32,
    pub draws: u32,
    pub triangles: u64,
    pub shadow_draws: u32,
    pub shadow_triangles: u64,
    pub current_hour: f32,
    pub clock_frozen: bool,
    pub all_item_ids: &'a [String],
    pub zombie_types: &'a [&'static str],
    pub nearest_poi: Option<(String, Vec3)>,
    pub camp_spawn: Option<Vec3>,
    /// Ashford teleport spots: (label, x/z with y 0; the teleport finds the ground).
    pub city_spots: Vec<(&'static str, Vec3)>,
    /// New Halden teleport buttons (copied from the cache each frame; a short list).
    pub metro_spots: Vec<metro_spots::NewHaldenSpot>,
    /// Lake boat buttons (`--boat=` spots), rebuilt each frame.
    pub boat_spots: Vec<boat_spots::BoatSpot>,
    /// Horse buttons (`--horse=herd` spot).
    pub horse_spots: Vec<horse_spots::HorseSpot>,
}

/// Ticks frame-time history, renders the dev window when open, applies actions,
/// and keeps god mode active.
///
/// Returns true if the user closed the window via its title-bar (X) button this frame
/// so the caller can leave the cursor uncaptured until the next click.
pub fn update_dev_panel(
    ctx: &egui::Context,
    state: &mut DevPanelState,
    render: &RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    session: &mut SessionState,
) -> bool {
    if session.last_dt > 0.0 {
        state.history.push(session.last_dt * MS_PER_SECOND);
    }

    if state.light_radii {
        light_radii::draw(ctx, render);
    }
    zombie_views::draw(ctx, render, state);
    nav_view::draw(ctx, render, state);
    let was_open = state.open;
    if state.open {
        state.stats_timer += session.last_dt;
        let latest_ms = state.history.as_slice().last().copied().unwrap_or_else(|| {
            if render.fps > 0.0 {
                MS_PER_SECOND / render.fps
            } else {
                0.0
            }
        });
        if !was_open || state.stats_timer >= STATS_UPDATE_INTERVAL {
            state.stats_timer = 0.0;
            state.shown_fps = render.fps;
            state.shown_ms = latest_ms;
        }

        let (player_pos, player_yaw) = actors
            .player_ctrl
            .as_ref()
            .map_or((actors.player, 0.0), |p| (p.position, p.yaw));
        let (draws, triangles, shadow_draws, shadow_triangles) =
            render.renderer.as_ref().map_or((0, 0, 0, 0), |r| {
                (
                    r.last.draws,
                    r.last.triangles,
                    r.last.shadow_draws,
                    r.last.shadow_triangles,
                )
            });
        let nearest_poi = resolve_nearest_poi(state, world, player_pos);
        let camp_spawn = camp_spawn_pos(world);
        let city_spots = city_spots(world);
        let eye_height = actors.camera_rig.as_ref().map_or(0.0, |r| r.eye_height);
        if state.metro_spots.is_none() {
            state.metro_spots = metro_spots::new_halden_spots(world, eye_height);
        }
        let metro_spots = state.metro_spots.clone().unwrap_or_default();
        if state.horse_spots.is_none() && world.world_gen.is_some() {
            state.horse_spots = Some(horse_spots::horse_spots(world));
        }
        let view = DevPanelView {
            player_pos,
            player_yaw,
            shown_fps: state.shown_fps,
            shown_ms: state.shown_ms,
            draws,
            triangles,
            shadow_draws,
            shadow_triangles,
            current_hour: play.hour,
            clock_frozen: play.clock_frozen,
            all_item_ids: all_item_ids(),
            zombie_types: DEV_ZOMBIE_TYPES,
            nearest_poi,
            camp_spawn,
            city_spots,
            metro_spots,
            boat_spots: boat_spots::boat_spots(world, actors),
            horse_spots: state.horse_spots.clone().unwrap_or_default(),
        };
        let actions = draw_dev_panel(ctx, state, &view);
        if !actions.is_empty() {
            apply_dev_actions(&actions, state, world, actors, play, session);
        }
        state.wants_keyboard_input = state.open && ctx.egui_wants_keyboard_input();
    } else {
        state.wants_keyboard_input = false;
    }

    maintain_god_mode(state.god_mode, actors, play);
    actions::maintain_landing(state, world, actors);
    if !state.open {
        state.wants_keyboard_input = false;
    }
    was_open && !state.open
}

fn all_item_ids() -> &'static [String] {
    static IDS: OnceLock<Vec<String>> = OnceLock::new();
    IDS.get_or_init(|| {
        DEV_ALL_ITEM_IDS
            .iter()
            .map(|id| (*id).to_string())
            .collect()
    })
}

/// The city core, the street where the camp road enters, the middle of the camp road, and the lake shore.
fn city_spots(world: &WorldState) -> Vec<(&'static str, Vec3)> {
    let Some(generator) = world.world_gen.as_ref() else { return Vec::new() };
    let mut extra = Vec::new();
    if let Some(lake) = generator.lake() {
        // The first dock starts on the beach: a dry spot looking over the water
        let shore = lake.docks.first().map_or(lake.center, |d| d.start);
        extra.push(("Lake", Vec3::new(shore.x, 0.0, shore.y)));
    }
    let Some(city) = generator.city() else { return extra };
    let core = city.origin + glam::Vec2::splat(city.size * 0.5);
    let mut spots = vec![("City core", core), ("City entry", city.entry)];
    if let (Some(a), Some(b)) = (city.road.first(), city.road.last()) {
        spots.push(("Camp road", (*a + *b) * 0.5));
    }
    spots.into_iter().map(|(label, p)| (label, Vec3::new(p.x, 0.0, p.y))).chain(extra).collect()
}

fn camp_spawn_pos(world: &WorldState) -> Option<Vec3> {
    let camp = world.camps.first()?;
    let y = world
        .physics
        .ground_height(camp.x, camp.y)
        .unwrap_or_else(|| world.height(camp.x, camp.y));
    Some(Vec3::new(camp.x, y, camp.y))
}

fn resolve_nearest_poi(
    state: &mut DevPanelState,
    world: &WorldState,
    player_pos: Vec3,
) -> Option<(String, Vec3)> {
    let mut best_marker: Option<(&str, Vec3, f32)> = None;
    for (name, positions) in &world.poi_markers {
        for &pos in positions {
            let d2 = (pos.x - player_pos.x).powi(2) + (pos.z - player_pos.z).powi(2);
            if best_marker.is_none_or(|(_, _, best_d2)| d2 < best_d2) {
                best_marker = Some((name.as_str(), pos, d2));
            }
        }
    }
    if let Some((name, pos, _)) = best_marker {
        let offset = poi_adjacent_offset(world, name);
        let spot = dev_adjacent_poi_spot(player_pos, pos, offset);
        return Some((name.to_string(), spot));
    }

    let wgen = world.world_gen.as_ref()?;
    let chunk = IVec2::new(
        (player_pos.x / WorldGenerator::CHUNK_SIZE).floor() as i32,
        (player_pos.z / WorldGenerator::CHUNK_SIZE).floor() as i32,
    );
    if state.cached_poi_chunk != Some(chunk) {
        let mut best: Option<(String, Vec3, f32)> = None;
        for dz in -POI_SEARCH_CHUNK_RADIUS..=POI_SEARCH_CHUNK_RADIUS {
            for dx in -POI_SEARCH_CHUNK_RADIUS..=POI_SEARCH_CHUNK_RADIUS {
                let (pois, _) = wgen.chunk_contents(IVec2::new(chunk.x + dx, chunk.y + dz));
                for poi in pois {
                    let d2 = (poi.position.x - player_pos.x).powi(2)
                        + (poi.position.z - player_pos.z).powi(2);
                    if best.as_ref().is_none_or(|(_, _, best_d2)| d2 < *best_d2) {
                        best = Some((poi.building_id, poi.position, d2));
                    }
                }
            }
        }
        state.cached_poi = best.map(|(name, pos, _)| {
            let offset = poi_adjacent_offset(world, &name);
            (name, dev_adjacent_poi_spot(player_pos, pos, offset))
        });
        state.cached_poi_chunk = Some(chunk);
    }
    state.cached_poi.clone()
}

fn poi_adjacent_offset(world: &WorldState, building_id: &str) -> f32 {
    if let Some(wgen) = world.world_gen.as_ref()
        && let Some(def) = wgen.poi_config().get(building_id)
    {
        return def.reach() + wgen.poi_config().lot_margin + DEV_POI_APPROACH_BUFFER;
    }
    DEV_DEFAULT_POI_OFFSET
}
