//! Helpers for the per-frame vehicle ramming step.

use glam::{IVec2, Mat4, Vec3};
use world::WorldGenerator;

use crate::car_solid::ParkedCarSolids;
use crate::play::PlayState;
use crate::streaming::Streamer;
use crate::wildlife::{FIRST_ANIMAL_ID, Wildlife};
use crate::zombies::Zombies;

/// Plays the tailgate thunk when the trunk screen closes, and remembers its state.
pub(super) fn handle_tailgate(
    open_trunk: Option<&str>,
    trunk_was_open: &mut bool,
    audio: &mut Option<audio::Audio>,
    player_pos: Vec3,
) {
    // The tailgate: swinging shut (trunk screen closed) gets the door thunk
    let trunk_open_now = open_trunk.is_some();
    if *trunk_was_open
        && !trunk_open_now
        && let Some(a) = audio.as_mut()
    {
        a.play_at("car_door", player_pos);
    }
    *trunk_was_open = trunk_open_now;
}

/// Respawns the cars of loaded chunks and stores the cars of chunks that unloaded.
pub(super) fn sync_car_chunks(
    cars: &mut game::Cars,
    streamer: &Streamer,
    gone_scratch: &mut Vec<IVec2>,
) {
    for c in streamer.chunks.keys() {
        cars.respawn_chunk(*c);
    }
    gone_scratch.clear();
    gone_scratch.extend(
        cars.live_cars()
            .filter(|c| !c.is_driven())
            .map(|c| game::chunk_of(c.body.position, WorldGenerator::CHUNK_SIZE))
            .filter(|k| !streamer.chunks.contains_key(k)),
    );
    for &k in gone_scratch.iter() {
        cars.store_chunk(k);
    }
}

/// The tailgate swings open for the car whose trunk screen is open.
pub(super) fn set_trunk_targets(cars: &mut game::Cars, open_trunk: Option<&str>) {
    for c in cars.live_cars_mut() {
        c.trunk_target_open = !c.is_driven() && open_trunk == Some(c.id.as_str());
    }
}

/// Keeps the parked-car solids in step with the live cars.
pub(super) fn sync_car_solids(
    cars: &game::Cars,
    car_solids: &mut ParkedCarSolids,
    physics: &mut physics::PhysicsWorld,
    solids_scratch: &mut Vec<(String, Mat4, bool)>,
) {
    let mut solid_count = 0;
    for (i, c) in cars.live_cars().enumerate() {
        solid_count += 1;
        let mat = c.draw_state().world_matrix;
        let driven = c.is_driven();
        if i < solids_scratch.len() {
            solids_scratch[i].0.clear();
            solids_scratch[i].0.push_str(&c.id);
            solids_scratch[i].1 = mat;
            solids_scratch[i].2 = driven;
        } else {
            solids_scratch.push((c.id.clone(), mat, driven));
        }
    }
    solids_scratch.truncate(solid_count);
    car_solids.sync(physics, solids_scratch);
}

/// Runs over zombies and wildlife, applies the hits, and returns how many targets were hit.
pub(super) fn run_over_targets(
    cars: &mut game::Cars,
    zombies: &mut Zombies,
    wildlife: &mut Option<&mut Wildlife>,
    targets_scratch: &mut Vec<(u64, Vec3)>,
    audio: &mut Option<audio::Audio>,
    player_pos: Vec3,
) -> usize {
    targets_scratch.clear();
    targets_scratch.extend(
        zombies
            .list
            .iter()
            .filter(|q| !q.health.is_dead())
            .map(|q| (q.id, q.position)),
    );
    if let Some(w) = wildlife.as_ref() {
        targets_scratch.extend(
            w.sim
                .list
                .iter()
                .filter(|a| !a.is_dead() && !a.retired)
                .map(|a| (a.id, a.position)),
        );
    }
    let mut hits_this_frame = 0usize;
    for (id, dmg, kb) in cars.run_over(targets_scratch) {
        hits_this_frame += 1;
        match wildlife.as_deref_mut() {
            Some(w) if id >= FIRST_ANIMAL_ID => {
                w.sim.hit(id, dmg, kb);
            }
            _ => {
                zombies.hit(id, dmg, kb);
            }
        }
        if let Some(a) = audio.as_mut() {
            a.play_at("car_impact", player_pos);
        }
    }
    hits_this_frame
}

/// Engine, crash and horn sounds for this frame.
pub(super) fn update_car_audio(
    horn: bool,
    crash: bool,
    audio: &mut Option<audio::Audio>,
    player_pos: Vec3,
    car_horn_cooldown: &mut f32,
    dt: f32,
) {
    if let Some(a) = audio.as_mut() {
        // A horn blips once per press, not every frame it is held
        *car_horn_cooldown = (*car_horn_cooldown - dt).max(0.0);
        if horn && *car_horn_cooldown <= 0.0 {
            a.play_at("car_horn", player_pos);
            *car_horn_cooldown = 0.45;
        }
        if crash {
            a.play_at("car_impact", player_pos);
        }
    }
}

/// Righted the 4x4: audio + toast + a solid camera jolt.
pub(super) fn handle_flip_recovered(
    flip_recovered: bool,
    car_camera: &mut game::CarCamera,
    audio: &mut Option<audio::Audio>,
    player_pos: Vec3,
    play: Option<&mut PlayState>,
) {
    if flip_recovered {
        car_camera.add_shake(0.40);
        if let Some(a) = audio.as_mut() {
            a.play_at("car_impact", player_pos);
        }
        if let Some(play_state) = play {
            play_state.show_toast("Righted the 4x4".into());
        }
    }
}
