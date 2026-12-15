//! Input, zombie-core and bite phases of the simulation update.

use glam::Vec3;

use super::super::frame_sim_zombies::{step_zombies_and_events, ZombieStepOut};
use super::super::minimap_noise::MinimapRings;
use super::super::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};
use crate::combat::Combat;
use crate::downed_play::DownedPlay;
use crate::horse_view::HorseView;
use crate::player_visual::PlayerVisual;
use crate::zombies::types::ToxicBurst;
use crate::zombies::Zombies;

/// Takes the combat noises into the reused scratch buffer, clearing the combat list.
pub(super) fn collect_noises(actors: &mut ActorsState, noises_scratch: &mut Vec<(Vec3, f32)>) {
    if let Some(c) = actors.combat.as_mut() {
        noises_scratch.extend(c.noises.iter().map(|n| (n.position, n.radius)));
        // Read once here: the list only waits during a hit pause, so nothing is heard twice (R57-08)
        c.noises.clear();
    }
}

/// Copies this frame's noises into the horses before the zombies take the list (R51-06a).
pub(super) fn prime_horse_noises(actors: &mut ActorsState, noises_scratch: &[(Vec3, f32)]) {
    // Wild horses hear the combat noises and the zombie-list noises (car and boat engines, screams).
    // Copied here, before the zombies take that list, so each noise reaches them exactly once (R51-06a).
    if let Some(h) = actors.horses.as_mut() {
        h.sim.begin_noises(noises_scratch, &actors.scream_noises);
    }
}

/// Whether the player stands in a camp safe zone this frame, updating the last camp entered.
pub(super) fn player_safe_zone(
    world: &WorldState,
    actors: &ActorsState,
    play: &mut PlaySide,
) -> bool {
    // Zombies can't reach a player on a ladder (they bang instead), and the camp seals the player off
    let safe = world.world_gen.as_ref().is_some_and(|g| {
        g.settlements()
            .iter()
            .any(|s| s.contains(actors.player, 0.0, g.config()))
    }) && play
        .play
        .as_ref()
        .is_none_or(|p| p.camp.nights.camp_safe());
    // The last camp entered becomes the respawn camp (SettlementWatcher.cs)
    if let (Some(g), Some(pl)) = (world.world_gen.as_ref(), play.play.as_mut()) {
        pl.camp
            .settlements
            .update(actors.player, g.settlements(), g.config());
    }
    safe
}

/// Mega-herd step, the zombie world step, horses and toxic effects. Returns the hit source,
/// biggest knockback and the accumulated bites.
#[allow(clippy::too_many_arguments)]
pub(super) fn step_zombie_core(
    dt: f32,
    alive: bool,
    z: &mut Zombies,
    player: Vec3,
    combat: &mut Option<Combat>,
    player_ctrl: Option<&mut game::Player>,
    player_visual: Option<&mut PlayerVisual>,
    guard: &mut game::GuardState,
    heard_scratch: &mut Vec<game::zombie::Noise>,
    scream_noises: &mut Vec<game::zombie::Noise>,
    horses: Option<&mut HorseView>,
    riding: &game::Riding,
    noise_rings: &mut MinimapRings,
    world: &WorldState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
    audio: &mut crate::app::state::AudioState,
    noises_scratch: &[(Vec3, f32)],
    bites_scratch: &mut Vec<f32>,
    toxic_clouds: &mut game::zombie::ToxicClouds,
    downed: &mut DownedPlay,
    render: &mut RenderState,
    player_unreachable: bool,
    player_in_safe_zone: bool,
    smoke_sight: f32,
    shield: &mut Option<crate::shields::HeldShield>,
) -> (Option<Vec3>, Vec3, Vec<f32>) {
    // V10 P3 RG: the off-hand shield's front cone follows the player's facing.
    let shield_forward = player_ctrl
        .as_ref()
        .map_or([0.0, -1.0], |p| [-p.yaw.sin(), -p.yaw.cos()]);
    if let (Some(play_state), Some(w)) = (play.play.as_mut(), world.world_gen.as_ref()) {
        crate::mega_herd_play::step_frame(
            dt,
            play_state,
            z,
            player,
            player_in_safe_zone,
            noises_scratch,
            scream_noises,
            &world.physics,
            w,
            session.seed as u64,
            &mut ui.hud,
            &mut play.rot_adapt,
            &play.region_play,
        );
    }
    let mut bites = std::mem::take(bites_scratch);
    bites.clear();

    // V10 C1 + P1: how visible the player is scales every zombie's notice range this frame.
    // PF: the traits' noise factor (clumsy) scales how well zombies notice the player.
    let noise_mul = play
        .play
        .as_ref()
        .map_or(1.0, |pl| crate::profession_play::mods(pl).noise_mul());
    let base_vis = crate::stealth_play::sense(
        play.hour,
        render.flashlight_on,
        player_ctrl.as_deref(),
        world.world_gen.as_deref(),
        play.play.as_ref().map_or(0.0, |pl| game::armor_run_noise(&pl.inventory, &pl.armor_cfg)),
    )
    .visibility
        * noise_mul;
    let stealth_reduce = play
        .play
        .as_ref()
        .map_or(0.0, |pl| pl.camp.skills.get_bonus("stealthReduce"));
    let blizzard_sight = crate::blizzard::zombie_notice_scale(play.blizzard.strength());
    z.player_visibility =
        (base_vis * (1.0 - stealth_reduce).max(0.25) * smoke_sight * blizzard_sight).clamp(0.0, 1.0);

    let z_out: ZombieStepOut = step_zombies_and_events(
        dt,
        z,
        alive,
        player,
        combat.as_ref(),
        player_ctrl,
        player_visual,
        guard,
        heard_scratch,
        scream_noises,
        player_unreachable,
        player_in_safe_zone,
        world.world_gen.as_deref(),
        &world.physics,
        play,
        &mut ui.hud,
        audio,
        &mut bites,
        noise_rings,
    );
    let (hit_from, big_knock) = (z_out.hit_from, z_out.big_knock);
    // R53-06: zombies go for the owned horse outside camp and hurt it (same camp test as the player)
    if let Some(h) = horses {
        let horse_in_camp = h.sim.tamed.as_ref().is_some_and(|t| {
            world.world_gen.as_ref().is_some_and(|g| {
                g.settlements()
                    .iter()
                    .any(|s| s.contains(t.position, 0.0, g.config()))
            })
        });
        let ridden = riding.horse_id().is_some() || h.sim.ride_phase.is_busy();
        crate::horse_danger::zombie_pass::run(
            &mut h.sim,
            z,
            [player.x, player.z],
            horse_in_camp,
            ridden,
            dt,
        );
    }
    apply_toxic(
        dt,
        alive,
        z,
        player,
        combat,
        downed,
        toxic_clouds,
        render,
        play,
        z_out.chill,
        z_out.toxic_bursts,
        z_out.acid_splashes,
        z_out.acid_player_dps,
        z_out.acid_player_hit,
        shield,
        shield_forward,
    );

    (hit_from, big_knock, bites)
}

/// Chills the player from frozen bites and applies the toxic clouds to player and zombies.
#[allow(clippy::too_many_arguments)]
fn apply_toxic(
    dt: f32,
    alive: bool,
    z: &mut Zombies,
    player: Vec3,
    combat: &mut Option<Combat>,
    downed: &mut DownedPlay,
    toxic_clouds: &mut game::zombie::ToxicClouds,
    render: &mut RenderState,
    play: &mut PlaySide,
    chill: f32,
    toxic_bursts: Vec<ToxicBurst>,
    acid_splashes: Vec<game::zombie::AcidSplash>,
    acid_player_dps: f32,
    acid_player_hit: f32,
    shield: &mut Option<crate::shields::HeldShield>,
    forward: [f32; 2],
) {
    // R32-06/07: frozen bites chill the body; bloater bursts make toxic clouds.
    if chill > 0.0
        && let Some(temp) = play.temperature.as_mut()
    {
        temp.body.chill(chill);
    }
    for b in toxic_bursts {
        render.toxic_cloud_view.spawn(b.position, b.radius, b.duration);
        toxic_clouds.spawn(game::zombie::ToxicBurst {
            pos: b.position,
            radius: b.radius,
            seconds: b.duration,
            player_dps: b.player_dps,
            zombie_dps: b.zombie_dps,
        });
    }
    // V10 Z1: a short green puff at impact; the lasting puddle is drawn as a ground disc.
    for s in &acid_splashes {
        render.toxic_cloud_view.spawn(s.pos, s.radius * 0.6, s.seconds.min(0.8)); // new: DECISIONS 2026-12-09
    }
    toxic_clouds.update(dt);
    render.toxic_cloud_view.update(dt);
    if alive {
        let (player_dps, _) = toxic_clouds.damage_at(player);
        // V10 P3 RG: a raised shield in front blocks the spitter's spit (riot stops part, wood none).
        let mut acid_hit = acid_player_hit;
        if shield.is_some() {
            acid_hit = acid_splashes
                .iter()
                .filter(|s| s.hits(player))
                .map(|s| {
                    let from = [s.from.x - player.x, s.from.z - player.z];
                    crate::shields::held::block_bullet(shield, crate::shields::config::shared(), forward, from, s.damage)
                })
                .sum();
        }
        let total = player_dps * dt + acid_player_dps * dt + acid_hit;
        if total > 0.0
            && let Some(c) = combat.as_mut()
        {
            let now = downed.last_play_time();
            c.take_damage_with_downed(&[total], &mut downed.machine, now, false);
        }
    }
    for zb in &mut z.list {
        let (_, zombie_dps) = toxic_clouds.damage_at(zb.position);
        if zombie_dps > 0.0 && !zb.health.is_dead() {
            let mut info = game::DamageInfo::new(zombie_dps * dt);
            info.damage_type = "toxic".to_string();
            zb.health.take_damage(info);
        }
    }
}

/// Routes queued bites to the player (guard block, downed handling, hit reaction).
#[allow(clippy::too_many_arguments)]
pub(super) fn apply_bites(
    actors: &mut ActorsState,
    render: &mut RenderState,
    play: &mut PlaySide,
    session: &SessionState,
    audio: &mut crate::app::state::AudioState,
    bites: &[f32],
    hit_from: Option<Vec3>,
    big_knock: Vec3,
) {
    // V10 C7-WIRE: a raised off-hand shield takes part of each melee bite first.
    let bites = crate::app::shield_hold::block_bites(actors, bites, hit_from);
    crate::app::frame_sim_player::apply_player_bites(
        actors.combat.as_mut(),
        &mut actors.downed,
        actors.player_visual.as_mut(),
        actors.player_ctrl.as_ref(),
        &mut actors.hit_react,
        actors.player,
        &bites,
        hit_from,
        big_knock,
        render,
        play,
        session,
        audio,
    );
}
