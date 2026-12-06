//! `--hit-feel=fight|gun|horde20` test poses on flat plains outside camp (R55-01).

use engine::Gpu;
use glam::{Vec2, Vec3};

use crate::app::metro_flags::yaw_facing;
use crate::app::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};

use super::gear::equip_test_weapon;
use super::horse::find_plains_anchor;
use super::tp::{apply_biome_tp, teleport_player_and_stream};


/// Deterministic flat-plains combat poses for `--hit-feel=<pose>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitFeelFlag {
    Fight,
    Gun,
    Horde20,
}

impl HitFeelFlag {
    /// Parses a `HIT_FEEL_FLAG_NAMES` entry (case-insensitive). Anything else is `None`.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "fight" => Some(Self::Fight),
            "gun" => Some(Self::Gun),
            "horde20" => Some(Self::Horde20),
            _ => None,
        }
    }

    /// The flag name as typed on the command line.
    pub fn key(self) -> &'static str {
        match self {
            Self::Fight => "fight",
            Self::Gun => "gun",
            Self::Horde20 => "horde20",
        }
    }
}

const GUN_AMMO_COUNT: u32 = 36;
const FIGHT_PITCH_RAD: f32 = -0.15;
const GUN_PITCH_RAD: f32 = -0.08;
const HORDE20_PITCH_RAD: f32 = -0.25;
const SHOWCASE_IDLE_SEC: f32 = 2.0;

/// Finds an open flat-plains spot well outside camp (`120..1200 m`), facing outward from camp.
pub(super) fn hit_feel_plains_pose(wgen: &world::WorldGenerator) -> Option<(Vec2, f32)> {
    let xz = find_plains_anchor(wgen)?;
    let camp = wgen
        .settlements()
        .first()
        .map_or(Vec2::ZERO, |s| Vec2::new(s.center.x, s.center.z));
    let out = (xz - camp).normalize_or(Vec2::Y);
    Some((xz, yaw_facing(out)))
}

/// Applies `--hit-feel=<pose>` on flat plains outside camp with clean zombies and equipped weapon.
#[allow(clippy::too_many_arguments)]
pub(super) fn apply_hit_feel_flag(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
    flag: HitFeelFlag,
) {
    if let Some(world_gen) = world.world_gen.clone()
        && let Some((xz, yaw)) = hit_feel_plains_pose(&world_gen)
    {
        teleport_player_and_stream(gpu, render, world, actors, session, xz, yaw);
    } else {
        apply_biome_tp(gpu, render, world, actors, session, world::BiomeId::Plains);
    }
    if let Some(z) = actors.zombies.as_mut() {
        z.list.clear();
    }
    let Some((pos, yaw)) = actors.player_ctrl.as_ref().map(|p| (p.position, p.yaw)) else {
        return;
    };
    let forward = game::yaw_forward(yaw);
    let face_player_yaw = yaw + std::f32::consts::PI;

    // R87: a scene's `wear` weapon of "shotgun" makes the gun pose a shotgun fight; otherwise the pistol.
    let shotgun = flag == HitFeelFlag::Gun && session.test_flags.wear.as_ref().is_some_and(|w| w.0 == "shotgun");
    let weapon = match flag {
        HitFeelFlag::Fight | HitFeelFlag::Horde20 => "bat",
        HitFeelFlag::Gun if shotgun => "shotgun",
        HitFeelFlag::Gun => "pistol",
    };
    equip_test_weapon(render, world, actors, play, weapon);

    if flag == HitFeelFlag::Gun
        && let Some(ps) = play.play.as_mut()
    {
        let ammo = if shotgun { "shells_12g" } else { "pistol_ammo" };
        let have = ps.inventory.count(ammo);
        if have < GUN_AMMO_COUNT {
            ps.inventory.add(ammo, GUN_AMMO_COUNT - have);
        }
    }

    let pitch = match flag {
        HitFeelFlag::Fight => FIGHT_PITCH_RAD,
        HitFeelFlag::Gun => GUN_PITCH_RAD,
        HitFeelFlag::Horde20 => HORDE20_PITCH_RAD,
    };
    if let Some(rig) = actors.camera_rig.as_mut() {
        rig.pitch = pitch;
        if session.scene == "play" && !session.free_cam {
            render.camera = rig.camera(&pos, &world.physics);
        }
    }

    let ground = |x: f32, z: f32| {
        world
            .physics
            .ground_height(x, z)
            .unwrap_or_else(|| world.height(x, z))
    };
    let spawn_at = |zombies: &mut crate::zombies::Zombies, xz: Vec3| {
        let y = ground(xz.x, xz.z);
        zombies.spawn_idle_showcase(
            "walker",
            Vec3::new(xz.x, y, xz.z),
            face_player_yaw,
            SHOWCASE_IDLE_SEC,
        );
    };

    match flag {
        HitFeelFlag::Fight => {
            if let Some(z) = actors.zombies.as_mut() {
                spawn_at(z, pos + forward * 1.6);
                spawn_at(z, pos + forward * 2.1);
            }
        }
        HitFeelFlag::Gun => {
            let aim_at = render.camera.position + render.camera.forward() * 8.0;
            if let Some(z) = actors.zombies.as_mut() {
                spawn_at(z, aim_at);
                spawn_at(z, aim_at + forward * 1.2);
            }
        }
        HitFeelFlag::Horde20 => {
            if let Some(z) = actors.zombies.as_mut() {
                z.spawn_ring("walker", pos, 20, 6.0, 16.0, &world.physics);
            }
            ui.dev_panel.god_mode = true;
        }
    }
}
