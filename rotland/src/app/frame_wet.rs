//! Wet world per frame (R88): the puddles follow the wetness of the weather, and the player's steps
//! leave footprints in snow and mud (and on wet ground). Zombies leave no prints yet.

use glam::Vec2;

use super::state::{ActorsState, PlaySide, WorldState};
use crate::footprints::FootprintFx;
use crate::fire_play::FirePlay;
use crate::ground_discs::{GroundDisc, GroundDiscs};
use crate::puddles::PuddleFx;

/// The puddles and footprints of the world, kept in the render state so they can be drawn.
#[derive(Default)]
pub struct WetWorld {
    pub puddles: PuddleFx,
    pub footprints: FootprintFx,
    /// R89: grass fires (cells, molotov pools); the char marks are `fire_marks`.
    pub fire: FirePlay,
    /// R89: char marks of burnt cells, rebuilt by `frame_fire` when a cell burns out.
    pub fire_marks: Vec<GroundDisc>,
    /// R89: the disc renderer for the char marks (made on first draw).
    pub fire_char: Option<GroundDiscs>,
}

impl WetWorld {
    /// A new world starts dry with no prints.
    pub fn clear(&mut self) {
        self.puddles.clear();
        self.footprints.clear();
        self.fire.clear();
        self.fire_marks.clear();
    }
}

/// R89: the char-mark batch for drawing (None when nothing has burnt). Borrows only the two
/// fields it needs, so the other draws can still use the rest of the wet world.
pub fn fire_char_batch<'a>(
    renderer: &'a mut Option<GroundDiscs>,
    marks: &[GroundDisc],
    color: Option<[u8; 4]>,
    device: &wgpu::Device,
) -> Option<engine::render::SkinnedBatch<'a>> {
    let color = color?;
    let renderer = renderer.get_or_insert_with(|| GroundDiscs::new("fire char marks", color));
    renderer.batch(device, marks.iter().copied(), 0.0)
}

/// Updates puddles and footprints for this frame. Needs a weather system and the world generator.
pub fn update_wet_world(dt: f32, play: &PlaySide, wet: &mut WetWorld, world: &WorldState, actors: &ActorsState) {
    let (Some(generator), Some(weather)) = (world.world_gen.as_deref(), play.weather.as_ref()) else {
        return;
    };
    let dt_game = if play.clock_frozen { 0.0 } else { dt };
    let player = actors.player;
    let wetness = weather.wetness();
    wet.puddles.update(dt_game, player, wetness, weather.seed(), generator);
    wet.footprints.tick(dt_game);
    let Some(ctrl) = actors.player_ctrl.as_ref() else {
        return;
    };
    if !(ctrl.on_floor && ctrl.horizontal_speed() >= 0.5) {
        return;
    }
    let surface = wet.footprints.surface_for(generator.biome(player.x, player.z).key(), wetness);
    let ground = generator.height(player.x, player.z);
    wet.footprints.walk(Vec2::new(player.x, player.z), ground, ctrl.yaw, ctrl.is_sprinting, surface);
}
