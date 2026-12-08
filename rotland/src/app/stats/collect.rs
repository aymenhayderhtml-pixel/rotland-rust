//! Runtime statistics: the frame groups collected for tests, benchmarks, and debug dumps.

use engine::GameStats;

use super::play::{play_camp_stats, play_state_stats};
use super::super::state::{
    ActorsState, AudioState, PlaySide, RenderState, SessionState, UiState, WorldState,
};
use super::world::{breach_stats, siege_stats, world_extra_stats};

/// Collects runtime statistics for headless tests, benchmarks, and debug dumps.
pub fn get_stats(
    render: &RenderState,
    world: &WorldState,
    actors: &ActorsState,
    play: &PlaySide,
    _ui: &UiState,
    session: &SessionState,
    audio: &AudioState,
) -> GameStats {
    let mut s = GameStats::new();
    s.extend(base_stats(render, world, actors, session));
    s.extend(audio_stats(audio, world, actors, play));
    s.extend(stream_stats(world, actors, session));
    s.extend(play_state_stats(play, world, actors));
    s.extend(play_camp_stats(actors, play));
    s.extend(actor_stats(actors, play, world));
    s.extend(world_extra_stats(render, world, actors, play));
    s.extend(breach_stats(play));
    s.extend(siege_stats(world, actors, play));
    s
}

/// Renderer counters, physics, the player's position and ground check, and the scene name.
fn base_stats(
    render: &RenderState,
    world: &WorldState,
    actors: &ActorsState,
    session: &SessionState,
) -> GameStats {
    let mut s = GameStats::new();
    if let Some(r) = &render.renderer {
        s.insert("drawCalls".into(), r.last.draws.into());
        s.insert("triangles".into(), r.last.triangles.into());
        s.insert("shadowDrawCalls".into(), r.last.shadow_draws.into());
        s.insert("shadowTriangles".into(), r.last.shadow_triangles.into());
    }
    // V22-S3: what the occlusion pass skipped this frame (main view only; shadows are never culled).
    s.insert("occludedCells".into(), render.occlusion.cells.into());
    s.insert("occludedObjects".into(), render.occlusion.objects.into());
    s.insert("colliders".into(), world.physics.collider_count().into());
    let (x, z) = (actors.player.x, actors.player.z);
    s.insert(
        "playerPosition".into(),
        format!("{:.2} {:.2} {:.2}", actors.player.x, actors.player.y, actors.player.z).into(),
    );
    if let Some(h) = world.physics.ground_height(x, z) {
        // Must equal the generator's height (same triangles): a quick health check of the collision world
        s.insert(
            "groundCheck".into(),
            format!("physics {h:.3} vs terrain {:.3}", world.height(x, z)).into(),
        );
    }
    s.insert("scene".into(), session.scene.clone().into());
    s
}

/// Sound counters (counted even when muted), POI zombies, and the nearest zombie.
fn audio_stats(
    audio: &AudioState,
    world: &WorldState,
    actors: &ActorsState,
    play: &PlaySide,
) -> GameStats {
    let mut s = GameStats::new();
    if let Some(a) = &audio.audio {
        // Counted even when muted, so scripted runs can check sounds without playing them
        s.insert("soundsPlayed".into(), a.played.into());
        s.insert("zombieVoices".into(), play.voices_played.into());
        s.insert("poisCleared".into(), play.pois_cleared.into());
        if let Some(pz) = &world.poi_zombies {
            s.insert("poiZombiesAwake".into(), pz.awake_count().into());
            s.insert("poisVisited".into(), pz.visited_ids().len().into());
        }
        if let Some(z) = &actors.zombies {
            let near = z
                .list
                .iter()
                .filter(|q| !q.health.is_dead())
                .map(|q| q.position.distance(actors.player))
                .fold(f32::MAX, f32::min);
            s.insert("nearestZombie".into(), format!("{near:.1}").into());
        }
        s.insert("lastSound".into(), a.last_played.clone().into());
        s.insert("soundLive".into(), a.is_live().into());
    }
    s
}

/// Seed, streamed chunks, zombies, ladders, and climbing.
fn stream_stats(world: &WorldState, actors: &ActorsState, session: &SessionState) -> GameStats {
    let mut s = GameStats::new();
    s.insert("seed".into(), session.seed.into());
    if let Some(st) = &world.streamer {
        s.insert("groundChunks".into(), st.chunks.len().into());
        s.insert(
            "placedModels".into(),
            st.chunks.values().map(|c| c.placed.len()).sum::<usize>().into(),
        );
    }
    if let Some(z) = &actors.zombies {
        s.insert("zombies".into(), z.list.len().into());
        s.insert("zombiesAlive".into(), z.alive().into());
        // R86: live ragdolls (physics bodies) and corpses kept in the world
        s.insert("ragdollsLive".into(), z.ragdolls.live().into());
        s.insert("corpses".into(), z.list.iter().filter(|c| c.health.is_dead()).count().into());
        // R87: wound marks on living and dead zombies, lost limbs, and flying limb pieces
        s.insert("woundMarks".into(), z.gore.per.values().map(|g| g.wounds.len()).sum::<usize>().into());
        s.insert("limbsLost".into(), z.gore.per.values().map(|g| g.limbs.lost.len()).sum::<usize>().into());
        s.insert("looseLimbs".into(), z.gore.loose.len().into());
        s.insert("zombiesFar".into(), z.far_count().into());
    }
    if let Some(st) = &world.streamer {
        s.insert(
            "ladders".into(),
            st.chunks.values().map(|c| c.ladders.len()).sum::<usize>().into(),
        );
    }
    s.insert("climbing".into(), actors.climb.is_active().into());
    s
}

/// The horses, wildlife, combat, and player-controller counters.
fn actor_stats(actors: &ActorsState, play: &PlaySide, world: &WorldState) -> GameStats {
    let mut s = GameStats::new();
    if let Some(h) = &actors.horses {
        s.insert("wildHorses".into(), h.sim.horse_count().into());
        s.insert("horseHerds".into(), h.sim.herd_count().into());
        // R51-07: the tamed horse, for the save/load proof (coat, name, mode, place, feet on the ground)
        s.insert("tamedHorses".into(), usize::from(h.sim.tamed.is_some()).into());
        if let Some(t) = &h.sim.tamed {
            let ground = world.height(t.position.x, t.position.z);
            s.insert(
                "tamedHorse".into(),
                serde_json::json!({
                    "coat": t.coat.model_name(),
                    "name": t.name,
                    "mode": format!("{:?}", t.mode),
                    "x": t.position.x,
                    "y": t.position.y,
                    "z": t.position.z,
                    "feetAboveGround": t.position.y - ground,
                    "wildTwinAlive": t.wild_uid.is_some_and(|u| h.sim.herds.horses().any(|w| w.wild_uid == u)),
                }),
            );
        }
    }
    if let Some(w) = &actors.wildlife {
        s.insert("animals".into(), w.sim.live_count().into());
        let species: Vec<String> = w
            .sim
            .list
            .iter()
            .filter(|a| !a.is_dead())
            .map(|a| a.species_id.clone())
            .collect();
        s.insert("animalSpecies".into(), species.join(",").into());
    }
    if let Some(c) = &actors.combat {
        s.insert("playerHealth".into(), format!("{:.0}", c.health.current()).into());
        s.insert("kills".into(), c.kills.into());
        s.insert("shots".into(), c.shots.into());
        if let Some(play_state) = &play.play {
            s.insert("ammoBag".into(), play_state.inventory.count("pistol_ammo").into());
            s.insert("ammoMag".into(), play_state.last_shot.ammo.0.into());
        }
        s.insert("playerDead".into(), c.is_dead().into());
    }
    if let Some(p) = &actors.player_ctrl {
        s.insert(
            "playerSpeed".into(),
            format!("{:.2}", p.horizontal_speed()).into(),
        );
        s.insert("playerOnFloor".into(), p.on_floor.into());
        s.insert("playerCrouching".into(), p.crouching.into());
        s.insert("playerSprinting".into(), p.is_sprinting.into());
        s.insert(
            "playerStamina".into(),
            format!("{:.1}", p.stamina.current).into(),
        );
    }
    s
}
