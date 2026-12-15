//! v3 W4-LORDS live glue: while the player stands in a Horde Lord's territory, the lord comes
//! out as a named boss zombie (once per game day). Killing it cuts the territory's horde and
//! removes the lord. The region rules live in `game::region::lords`.

use std::sync::{Mutex, MutexGuard, OnceLock};

use glam::Vec3;

use crate::app::state::{PlaySide, WorldState};
use crate::zombies::Zombies;

/// The lord boss appears this far from the player (metres).
const SPAWN_MIN_M: f32 = 60.0; // new: DECISIONS 2026-12-15 (task: a spot ~60-120 m from the player)
const SPAWN_MAX_M: f32 = 120.0; // new: DECISIONS 2026-12-15 (task: a spot ~60-120 m from the player)
/// Ground spots tried around the player before giving up this frame.
const SPAWN_TRIES: usize = 8;

/// What the live glue remembers between frames.
#[derive(Default)]
struct Live {
    /// Last game day seen (clears the state when a new world starts).
    last_day: i32,
    /// Day the lord boss of the current territory was spawned (at most once per game day).
    spawn_day: i32,
    /// The lord out as a boss now: (name, territory id, zombie id).
    active: Option<(String, String, u64)>,
}

static LIVE: OnceLock<Mutex<Live>> = OnceLock::new();

fn live() -> MutexGuard<'static, Live> {
    let mutex = LIVE.get_or_init(|| Mutex::new(Live::default()));
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// Forgets the live lord state (called when a world or save is loaded).
pub(crate) fn reset() {
    *live() = Live::default();
}

/// One frame: spawn the lord boss of the player's territory, despawn it on leaving, and break the
/// horde when it is killed.
pub(crate) fn step(z: &mut Zombies, world: &mut WorldState, play: &mut PlaySide, player: Vec3) {
    if world.bosses.is_none() {
        return;
    }
    let day = play.clock.day;
    // The lord of the territory the player stands in, if any: (name, territory, strength).
    let here = {
        let Some(cfg) = play.region_play.cfg.as_ref() else { return };
        let region = &play.region_play;
        let territory = region
            .state
            .territory_at(cfg, player.x, player.z)
            .map(|t| t.id.clone());
        territory.and_then(|id| {
            game::region::lords::lord_in(&region.state, &id)
                .map(|l| (l.name.clone(), l.territory.clone(), l.strength))
        })
    };

    let mut live = live();
    if day < live.last_day || day < live.spawn_day {
        *live = Live { last_day: day, ..Live::default() };
    }
    live.last_day = day;

    // 1. The lord that is out: it died, or the player walked out of its territory.
    if let Some((name, territory, _zid)) = live.active.clone() {
        let (slain, alive) = match world.bosses.as_ref() {
            Some(rt) => (rt.lord_slain(&name), rt.lord_alive(&name)),
            None => (false, false),
        };
        if slain {
            live.active = None;
            if let Some(ev) = game::region::lords::slay(&mut play.region_play.state, &name)
                && let game::region::RegionEvent::LordSlain { name, .. } = ev
            {
                toast(play, format!("{name} is dead. The horde scatters."));
            }
        } else if alive {
            let still_here = here.as_ref().is_some_and(|(n, t, _)| *n == name && *t == territory);
            if !still_here {
                if let Some(rt) = world.bosses.as_mut() {
                    rt.despawn_lord(z, &name);
                }
                live.active = None;
            }
        } else {
            // The boss zombie vanished without a death report (reload, cleanup).
            live.active = None;
        }
    }

    // 2. In a lord's territory with no lord boss out: bring the named lord in, once per game day.
    if live.active.is_none()
        && live.spawn_day != day
        && let Some((name, territory, strength)) = here
    {
        let spot = spawn_spot(world, player, &name, day);
        if let (Some(at), Some(rt)) = (spot, world.bosses.as_mut())
            && !rt.lord_alive(&name)
            && let Some(zid) = rt.spawn_lord(z, &name, strength, at)
        {
            live.active = Some((name, territory, zid));
            live.spawn_day = day;
        }
    }
}

/// A walkable spot `SPAWN_MIN_M..SPAWN_MAX_M` from the player for the lord boss.
fn spawn_spot(world: &WorldState, player: Vec3, name: &str, day: i32) -> Option<Vec3> {
    let phase = day as f32 * 0.7 + name.bytes().map(f32::from).sum::<f32>() * 0.013;
    for i in 0..SPAWN_TRIES {
        let angle = phase + i as f32 * std::f32::consts::TAU / SPAWN_TRIES as f32;
        let dist = SPAWN_MIN_M + (SPAWN_MAX_M - SPAWN_MIN_M) * ((i as f32 * 0.37) % 1.0);
        let x = player.x + angle.cos() * dist;
        let z = player.z + angle.sin() * dist;
        if let Some(y) = world.physics.ground_height(x, z) {
            return Some(Vec3::new(x, y, z));
        }
    }
    None
}

fn toast(play: &mut PlaySide, text: String) {
    if let Some(ps) = play.play.as_mut() {
        ps.show_toast(text);
    }
}
