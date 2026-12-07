//! Zombie brain tests (R3-04). Pure, no window. Each test moves the zombie by the velocity the brain
//! returns (no collisions) on a flat chunk. Walker numbers come from data/zombies.json.

pub use game::DamageInfo;

pub use game::zombie::{
    AnimClip, BrainInput, BrainOutput, Noise, ZombieBehaviourDef, ZombieBrain, ZombieDef,
    ZombieDefs, ZombieState,
};

pub use glam::Vec3;

pub use physics::PhysicsWorld;

pub use crate::test_util::flat_world;

pub const DT: f32 = 1.0 / 60.0;

pub const WALKER: &str = "walker";

/// The data a test zombie needs, plus a flat world under it.
pub struct Rig {
    pub def: ZombieDef,
    pub tuning: ZombieBehaviourDef,
    pub world: PhysicsWorld,
}

pub fn rig() -> Rig {
    let defs = ZombieDefs::load_default().expect("data/zombies.json must load");
    Rig {
        def: defs.get(WALKER).expect("walker type").clone(),
        tuning: defs.behaviour.clone(),
        world: flat_world(),
    }
}

/// Where the test zombie stands: (10, 0, 10), facing -Z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub pos: Vec3,
    pub yaw: f32,
}

pub fn start() -> Body {
    Body {
        pos: Vec3::new(10.0, 0.0, 10.0),
        yaw: 0.0,
    }
}

pub fn make_brain(r: &Rig, seed: u64) -> ZombieBrain {
    // Screams and eating are random in the game; tests switch them off unless a test turns them on
    // (as Godot's tests did with ScreamChanceForTest = 0)
    let mut brain = ZombieBrain::new(&r.def, &r.tuning, start().pos, seed);
    brain.set_scream_chance(0.0);
    brain.set_eat_chance_override(Some(0.0));
    brain
}

/// This frame's input for `body`: no sounds, no hit, not dead.
pub fn sense<'a>(body: Body, world: &'a PhysicsWorld, target: Option<Vec3>) -> BrainInput<'a> {
    BrainInput {
        position: body.pos,
        yaw: body.yaw,
        on_floor: true,
        target,
        heard: &[],
        flow_dir: None,
        took_damage: None,
        is_dead: false,
        world,
        nearby_zombies: &[],
        corpses: &[],
        target_unreachable: false,
        leg_hit: false,
        player_in_safe_zone: false,
        water_depth: None,
    }
}

/// One frame: the brain thinks, then the body moves by the velocity it returns and turns to its yaw.
pub fn run_frame(brain: &mut ZombieBrain, body: &mut Body, ctx: BrainInput<'_>) -> BrainOutput {
    let out = brain.update(&ctx, DT);
    body.pos += out.velocity * DT;
    body.yaw = out.yaw;
    out
}

/// One ordinary frame with only a target (or none) to look at.
pub fn tick(
    brain: &mut ZombieBrain,
    body: &mut Body,
    world: &PhysicsWorld,
    target: Option<Vec3>,
) -> BrainOutput {
    let ctx = sense(*body, world, target);
    run_frame(brain, body, ctx)
}
