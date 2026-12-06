//! R90 `setup.nav_door_demo`: spawns an 8m x 8m enclosed house with an unboarded closed door,
//! places the player inside, puts the dog and hired companion outside behind solid walls, and warms navmesh.

use game::{DogMode, PlacedPart};
use glam::Vec3;

use crate::app::frame_input::build_mode;
use crate::app::state::{ActorsState, PlaySide, RenderState, WorldState};

/// Builds an 8m x 8m enclosed house centered 4m north of spawn (`cz = -4`) with a south `wall_door`,
/// moves the player well inside (`z = -6.0`), and positions Scout (SW) & companion (SE) outside.
pub(super) fn apply_nav_door_demo(
    render: &RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
) {
    let base_origin = actors.player;
    let center = base_origin + Vec3::new(0.0, 0.0, -4.0);

    let parts = &mut play.build_mode.base.parts;
    parts.clear();
    let mut id = 1u32;
    let mut push = |part: &str, x: f32, z: f32, yaw: f32| {
        let y = world.height(x, z);
        parts.push(PlacedPart {
            id,
            part: part.to_string(),
            position: Vec3::new(x, y, z),
            yaw,
            door_open: false,
            boards: 0,
            ..Default::default()
        });
        id += 1;
    };

    // South wall along `center.z + 4.0` (`z = 0`) with centered `wall_door` (`x = center.x`).
    push("wall_door", center.x, center.z + 4.0, 0.0);
    for gx in [-3.0_f32, -1.5, 1.5, 3.0] {
        push("wall", center.x + gx, center.z + 4.0, 0.0);
    }
    // North wall along `center.z - 4.0`.
    for gx in [-3.0_f32, -1.0, 1.0, 3.0] {
        push("wall", center.x + gx, center.z - 4.0, 0.0);
    }
    // West & east enclosing walls along `center.x +- 4.0`.
    let half_pi = std::f32::consts::FRAC_PI_2;
    for gz in [-3.0_f32, -1.0, 1.0, 3.0] {
        push("wall", center.x - 4.0, center.z + gz, half_pi);
        push("wall", center.x + 4.0, center.z + gz, half_pi);
    }

    if let Some(pack) = render.pack.as_ref() {
        build_mode::sync_colliders(&mut play.build_mode, &mut world.physics, pack);
    }

    // Center player well inside near middle of cabin facing south (`yaw = PI`), keeping both follow slots strictly inside.
    let ix = center.x;
    let iz = center.z - 0.6;
    let inside_pos = Vec3::new(ix, world.height(ix, iz), iz);
    if let Some(pc) = actors.player_ctrl.as_mut() {
        pc.position = inside_pos;
        pc.yaw = std::f32::consts::PI;
    }
    actors.player = inside_pos;

    let dog_x = center.x - 3.6;
    let dog_z = center.z + 6.0;
    let dog_at = Vec3::new(dog_x, world.height(dog_x, dog_z), dog_z);
    if let Some(dv) = actors.dogs.as_mut() {
        let hp = dv.sim.config.max_health;
        dv.sim.spawn_dog(dog_at, hp, DogMode::Follow, "Scout", 1, -1.0);
    }

    if let (Some(ps), Some(squad)) = (play.play.as_ref(), play.companions.as_mut()) {
        let hired = ps.camp.guild.manager().recruits().hired();
        let cx = center.x + 3.6;
        let cz = center.z + 6.2;
        let comp_at = Vec3::new(cx, world.height(cx, cz), cz);
        for r in hired {
            squad.set_spawn_position(&r.id, comp_at);
        }
    }

    world.nav.warm_around(center, 45.0, world.world_gen.as_deref(), &world.physics, &play.build_mode);
}
