//! Fire per frame (R89): steps the fire with the weather, hurts zombies and the player standing
//! in flames, feeds the flame and smoke particles, and keeps the char marks up to date.

use game::fire::{damage_per_s, CellState, FireEnv};
use glam::{Vec2, Vec3};
use game::damage::DamageInfo;

use super::state::{ActorsState, PlaySide, RenderState, WorldState};
use crate::ground_discs::GroundDisc;

/// Flame particles and damage use the burning cells nearest the player.
pub fn update_fire(
    dt: f32,
    play: &PlaySide,
    render: &mut RenderState,
    world: &WorldState,
    actors: &mut ActorsState,
) {
    let (Some(wg), Some(weather)) = (world.world_gen.as_deref(), play.weather.as_ref()) else {
        return;
    };
    let dt_game = if play.clock_frozen { 0.0 } else { dt };
    let env = FireEnv { wind: weather.wind(), wetness: weather.wetness(), raining: weather.raining() };
    let player = actors.player;
    render.wet.fire.update(dt_game, env, player, wg);
    let Some(grid) = render.wet.fire.grid() else { return };
    let cfg = grid.cfg();
    let intensity_at = |p: Vec2| match grid.state(grid.cell_of(p)) {
        Some(CellState::Burning { intensity, .. }) => intensity,
        _ => 0.0,
    };
    if let Some(zombies) = actors.zombies.as_mut() {
        let hits: Vec<(u64, Vec3, f32)> = zombies
            .list
            .iter()
            .filter(|z| !z.health.is_dead())
            .filter_map(|z| {
                let dmg = damage_per_s(cfg, intensity_at(Vec2::new(z.position.x, z.position.z)), true);
                (dmg > 0.0).then_some((z.id, z.position, dmg * dt_game))
            })
            .collect();
        for (id, pos, amount) in hits {
            let info = DamageInfo {
                amount,
                source: Some(1),
                hit_point: pos + Vec3::Y,
                direction: Vec3::ZERO,
                damage_type: "fire".to_string(),
                headshot: false,
                leg_hit: false,
            };
            zombies.hit(id, info, Vec3::ZERO);
        }
    }
    let here = damage_per_s(cfg, intensity_at(Vec2::new(player.x, player.z)), false) * dt_game;
    if here > 0.0 {
        let now = actors.downed.last_play_time();
        if let Some(combat) = actors.combat.as_mut() {
            combat.take_damage_with_downed(&[here], &mut actors.downed.machine, now, false);
        }
    }
    let flame_max = cfg.draw.flame_cells_max;
    let mut cells: Vec<(Vec3, f32)> = grid
        .burning_cells()
        .into_iter()
        .map(|(c, i, _)| {
            let ground = wg.height(c.x, c.y);
            (Vec3::new(c.x, ground, c.y), i)
        })
        .collect();
    cells.sort_by(|a, b| {
        let da = Vec2::new(a.0.x - player.x, a.0.z - player.z).length_squared();
        let db = Vec2::new(b.0.x - player.x, b.0.z - player.z).length_squared();
        da.total_cmp(&db)
    });
    cells.truncate(flame_max);
    render.particle_fx.spawn_fire(dt_game, &cells, env.wind);
    sync_marks(render, world);
}

/// Rebuilds the char-mark discs when a new cell has burnt out (only then, to keep it cheap).
fn sync_marks(render: &mut RenderState, world: &WorldState) {
    let Some(wg) = world.world_gen.as_deref() else { return };
    let Some(grid) = render.wet.fire.grid() else { return };
    let burnt = grid.burnt_cells();
    let newest_same = match (burnt.last(), render.wet.fire_marks.last()) {
        (Some(c), Some(d)) => c.x == d.pos.x && c.y == d.pos.z,
        (None, None) => true,
        _ => false,
    };
    if newest_same && burnt.len() == render.wet.fire_marks.len() {
        return;
    }
    let radius = grid.cfg().draw.decal_radius_m;
    let lift = grid.cfg().draw.mark_lift_m;
    render.wet.fire_marks = burnt
        .into_iter()
        .map(|c| GroundDisc { pos: Vec3::new(c.x, wg.height(c.x, c.y) + lift, c.y), radius })
        .collect();
}
