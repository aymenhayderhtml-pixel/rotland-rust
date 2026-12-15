//! Assembles the hub view for one frame and draws it.

use engine::egui;

use crate::app::state::{ActorsState, SessionState, WorldState};
use crate::{hub_ui, map_ui, storage_play};
use game::storage::StorageTarget;

/// Everything the hub view reads, already gathered by the caller.
pub(super) struct ViewData<'a> {
    pub play_state: &'a crate::play::PlayState,
    pub actors: &'a ActorsState,
    pub session: &'a SessionState,
    pub day: i32,
    pub dead: bool,
    pub storage: Option<&'a StorageTarget>,
    pub store: Option<&'a game::items::Inventory>,
    pub map: map_ui::MapView<'a>,
    pub dog: Option<hub_ui::DogView<'a>>,
}

pub(super) fn build_view(data: ViewData<'_>) -> hub_ui::HubView<'_> {
    let ViewData {
        play_state,
        actors,
        session,
        day,
        dead,
        storage,
        store,
        map,
        dog,
    } = data;
    hub_ui::HubView {
        inventory: Some(&play_state.inventory),
        hotbar: Some(&play_state.hotbar),
        item_registry: Some(&play_state.items),
        crafting: Some(&play_state.camp.crafting),
        recipe_registry: Some(&play_state.camp.recipes),
        skills: Some(&play_state.camp.skills),
        skill_registry: Some(play_state.camp.skills.registry()),
        bounty_manager: Some(&play_state.camp.bounties),
        // R60-08: the Jobs tab (Radio rows, Field Contracts board)
        distress: crate::app::frame_ui::job_view::distress_info(
            &play_state.camp.distress,
            play_state.camp.distress_config.max_accepted,
        ),
        guild: Some(play_state.camp.guild.manager()),
        wallet: Some(&play_state.camp.wallet),
        bank: Some(&play_state.camp.bank),
        difficulty_settings: Some(&play_state.camp.difficulty),
        difficulty_config: Some(&play_state.camp.difficulty_config),
        days_survived: day,
        play_time_seconds: session.play_time,
        kills: play_state.stats.kills(),
        kills_by_type: Some(play_state.stats.kills_by_type()),
        headshots: play_state.stats.headshots(),
        deaths: play_state.stats.deaths(),
        distance_metres: play_state.stats.distance_metres(),
        is_dead: dead,
        near_lit_campfire: play_state.camp.campfires.near_campfire(actors.player),
        player_pos: actors.player,
        dog,
        map: Some(map),
        health: actors
            .combat
            .as_ref()
            .map(|c| (c.health.current(), c.health.max())),
        trunk_inventory: store,
        trunk_max_weight: store.map_or(40.0, |s| s.max_weight()),
        storage_title: storage.map_or("Car trunk", |t| t.title()),
        list_label: storage_play::list_label(storage),
        // the hotbar decides what is in the hand (R20-02)
        equipped_weapon: play_state.hotbar.equipped_item_id(),
        // V10 N1: the small faction rep panel on the Profile tab
        factions: play_state
            .camp
            .factions_config
            .factions
            .iter()
            .map(|f| hub_ui::FactionRepView {
                name: f.name.clone(),
                rep: play_state.camp.factions.rep(&f.id),
                tier: play_state
                    .camp
                    .factions
                    .tier_name(&f.id, &play_state.camp.factions_config)
                    .to_string(),
                color: f.color.clone(),
            })
            .collect(),
        // V10 S2: the worn clothing strip on the Bag tab
        clothing: Some(&play_state.clothing),
        clothing_cfg: Some(&play_state.clothing_cfg),
        // V10 S5: the bag header weight and the rig's quick pouch slots
        carry: Some(crate::weight_play::carry_view(play_state)),
        // V10 P6: the Journal tab
        journal: Some(&play_state.journal),
        ..Default::default()
    }
}

/// Gathers the map/hub context, builds the view and draws it. Returns the clicked action.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_hub(
    ctx: &egui::Context,
    world: &mut WorldState,
    actors: &ActorsState,
    play_state: &mut crate::play::PlayState,
    state: &mut hub_ui::HubUiState,
    icons: &mut crate::hud::IconCache,
    session: &SessionState,
    day: i32,
    mine_shop: Option<(glam::Vec2, &str)>,
) -> Option<hub_ui::HubAction> {
    state.loadouts = play_state.loadouts.clone(); // V10 P5: the bag screen shows the saved slots
    let boat_marks = actors.boats.as_ref().map(|b| b.map_marks()).unwrap_or_default();
    let camps: &[glam::Vec2] = {
        if world.camps.is_empty()
            && let Some(g) = world.world_gen.as_ref()
        {
            world.camps = g
                .settlements()
                .iter()
                .map(|s| glam::Vec2::new(s.center.x, s.center.z))
                .collect();
        }
        &world.camps
    };
    // R59-08: the stable and kennel labels on the map, only while the map is open
    let pen_marks = crate::app::frame_pens::pen_map_marks(world);
    let yaw = actors.player_ctrl.as_ref().map_or(0.0, |p| p.yaw);
    let hub = gather_hub(world, actors, play_state, state, day);
    let map = build_map(
        play_state,
        actors,
        world,
        yaw,
        camps,
        &pen_marks,
        &boat_marks,
        &hub.job_pins,
        &hub.job_notes,
        &hub.mega_herds,
        mine_shop,
    );
    let view = build_view(ViewData {
        play_state,
        actors,
        session,
        day,
        dead: hub.dead,
        storage: hub.storage.as_ref(),
        store: hub.store,
        map,
        dog: hub.dog,
    });
    hub_ui::draw(ctx, state, &view, icons)
}

/// Fills the map tab from the player, the camp and the world.
#[allow(clippy::too_many_arguments)]
fn build_map<'a>(
    play_state: &'a crate::play::PlayState,
    actors: &'a ActorsState,
    world: &'a WorldState,
    yaw: f32,
    camps: &'a [glam::Vec2],
    pen_marks: &'a [(glam::Vec2, &'static str)],
    boat_marks: &'a [(glam::Vec2, f32)],
    job_pins: &'a [game::MapMarker],
    job_notes: &'a [String],
    mega_herds: &'a [(glam::Vec2, String)],
    mine_shop: Option<(glam::Vec2, &'a str)>,
) -> map_ui::MapView<'a> {
    map_ui::MapView {
        player_pos: Some(glam::Vec2::new(actors.player.x, actors.player.z)),
        player_yaw: yaw,
        map_state: &play_state.map,
        map_pins: &play_state.map_pins,
        generator: world.world_gen.as_deref(),
        camps,
        pen_marks,
        boats: boat_marks,
        motor_marker: actors.boats.as_ref().and_then(|b| b.motor_marker()),
        horse: actors
            .horses
            .as_ref()
            .and_then(|v| crate::horse_care_play::horse_map_mark(&v.sim)),
        bounties: play_state.camp.bounties.active(),
        camp_warning: play_state.camp.nights.map_warning(),
        job_pins,
        job_notes,
        mega_herds,
        mine_shop,
    }
}

/// The hub context gathered once per frame.
struct HubData<'a> {
    dead: bool,
    storage: Option<StorageTarget>,
    store: Option<&'a game::items::Inventory>,
    dog: Option<hub_ui::DogView<'a>>,
    job_pins: Vec<game::MapMarker>,
    job_notes: Vec<String>,
    mega_herds: Vec<(glam::Vec2, String)>,
}

fn gather_hub<'a>(
    world: &WorldState,
    actors: &'a ActorsState,
    play_state: &mut crate::play::PlayState,
    state: &mut hub_ui::HubUiState,
    day: i32,
) -> HubData<'a> {
    let dog = actors.dogs.as_ref().and_then(|d| {
        d.sim
            .dog()
            .filter(|g| !g.is_dead())
            .map(|g| (g, d.sim.config.feed_items.clone()))
    });
    // The map opens centred on the player (Godot MapView)
    if state.map_ui.centre == glam::Vec2::ZERO {
        state
            .map_ui
            .centre_on(glam::Vec2::new(actors.player.x, actors.player.z));
    }
    let dead = actors.combat.as_ref().is_some_and(|c| c.is_dead());
    // The storage the trunk screen shows: car trunk, saddlebags or boat hold (R61-08)
    let storage = actors.open_trunk.as_deref().and_then(StorageTarget::from_key);
    let store = storage.as_ref().and_then(|t| {
        storage_play::store_ref(
            t,
            actors.cars.as_ref(),
            actors.horses.as_ref().map(|h| &h.sim),
            actors.boats.as_ref(),
            actors.carts.as_ref().map(|c| c.carts()),
            Some(&actors.rafts),
        )
    });
    // Live board: deliver progress follows the bag
    play_state
        .camp
        .bounties
        .sync_bag_progress(&|id| play_state.inventory.count(id));
    // R60-10: job pins and notices for the map (accepted guild and distress jobs)
    let player_xz = glam::Vec2::new(actors.player.x, actors.player.z);
    let (job_pins, job_notes) = crate::app::frame_ui::job_view::job_pins(play_state, world, player_xz);
    let mega_herds = play_state.mega_herds.nearby_map_markers(player_xz);
    let dog = dog.as_ref().map(|(g, food)| hub_ui::DogView {
        name: g.name().to_string(),
        mode: format!("{:?}", g.mode()),
        hunger: 0.0,
        health: g.health().current(),
        max_health: g.health().max(),
        age: (day - g.bought_day).max(1) as u32,
        has_food_in_bag: food.iter().any(|f| play_state.inventory.has(f, 1)),
        pack_inventory: Some(g.pack()),
        pack_max_weight: g.pack().max_weight(),
        pack_slots: g.pack().slot_count(),
    });
    HubData {
        dead,
        storage,
        store,
        dog,
        job_pins,
        job_notes,
        mega_herds,
    }
}
