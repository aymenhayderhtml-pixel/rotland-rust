//! The per-frame teammate steps from `frame_team::update`: squad AI, zombie hits, events and drawing.

use super::*;

pub(super) fn tick_squad(
    squad: &mut CompanionSquad,
    z: &Zombies,
    frame: &TeamFrame,
    camp: Vec3,
    team: &mut TeamScratch,
    nav: &dyn game::nav::NavQuery,
    physics: &PhysicsWorld,
) {
    // Living zombies as teammates' wall-free targets (ids that fit u32 only)
    team.targets.clear();
    team.targets.extend(z.list.iter().filter(|q| !q.health.is_dead()).filter_map(|q| {
        u32::try_from(q.id).ok().map(|id| CompanionTarget { id, position: q.position })
    }));

    let world = CompanionWorld {
        player: frame.player,
        player_forward: game::yaw_forward(frame.player_yaw),
        camp,
        zombies: &team.targets,
    };
    let has_brute_near = z.list.iter().any(|q| {
        !q.health.is_dead()
            && q.special
                .as_ref()
                .is_some_and(|s| s.kind() == game::zombie::SpecialKind::Brute)
            && planar_dist(q.position, frame.player) <= 25.0
    });
    let smart_ctx = CompanionContext {
        smart_enabled: true,
        allow_ranged: true,
        player_health_frac: team.player_health_frac,
        is_night: team.is_night,
        is_storm: team.is_storm,
        is_rain: team.is_rain,
        has_brute_near,
        cover_candidates: &[],
    };
    let mover = CharacterMover::new(BODY_RADIUS, BODY_HEIGHT);
    let dt = frame.dt;
    let mut step_fn = |from: Vec3, step: Vec3| move_teammate(&mover, physics, from, step, dt);
    squad.tick_smart(&world, &smart_ctx, &mut step_fn, dt, &mut team.events, Some(nav), Some(physics));
}

pub(super) fn apply_zombie_attacks(
    squad: &mut CompanionSquad,
    z: &Zombies,
    team: &mut TeamScratch,
    dt: f32,
) {
    // Zombies in attack reach of a living teammate hit it at their own damage rate (cheap, no brain change)
    team.names.clear();
    squad.targets(&mut team.names);
    if !team.names.is_empty() {
        for q in z.list.iter().filter(|q| {
            !q.health.is_dead() && matches!(q.brain.state(), game::zombie::ZombieState::Attack)
        }) {
            let reach = q.def.attack_range;
            if let Some((id, _)) = team.names.iter().find(|(_, p)| planar_dist(*p, q.position) <= reach) {
                let per_second = q.def.attack_damage / q.def.attack_cooldown.max(MIN_ATTACK_COOLDOWN);
                squad.damage(id, per_second * dt, &mut team.events);
            }
        }
    }
}

pub(super) fn announce_events(
    z: &mut Zombies,
    team: &mut TeamScratch,
    hud: &mut Hud,
    factions: &mut game::factions::FactionState,
    faction_cfg: &game::factions::FactionsConfig,
) {
    for ev in team.events.drain(..) {
        match ev {
            CompanionEvent::Hit { zombie_id, damage, .. } => {
                // Like the camp guards: no kill XP for the player (game::zombie path via hit_unclaimed)
                z.hit_unclaimed(u64::from(zombie_id), DamageInfo::new(damage), Vec3::ZERO);
            }
            CompanionEvent::Downed { companion } => {
                // No hostile faction NPCs exist yet: losing a guild recruit is the closest NPC loss,
                // so the guild faction loses rep (V10 N1).
                factions.on_npc_killed(&faction_cfg.guild_faction, faction_cfg);
                announce(CompanionEvent::Downed { companion }, hud);
            }
            other => announce(other, hud),
        }
    }
}

pub(super) fn update_figures(
    squad: &CompanionSquad,
    hired: &[GuildRecruit],
    frame: &TeamFrame,
    team: &mut TeamScratch,
    anim_cfg: &TeamAnimConfig,
) {
    let dt = frame.dt;
    team.figures.clear();
    for draw in squad.draws() {
        let recruit = hired.iter().find(|r| r.id == draw.id);
        let (model, order_label, anim_role) = recruit.map_or(
            ("npc_guard", "Stay", NpcAnimRole::Guard),
            |r| (model_for_role(r.role), order_label(r.state), NpcAnimRole::from(r.role)),
        );
        let velocity = team
            .prev_positions
            .get(&draw.id)
            .filter(|_| dt > 0.0)
            .map_or(Vec3::ZERO, |prev| (draw.position - *prev) / dt);
        let just_hit = team
            .prev_health
            .get(&draw.id)
            .is_some_and(|prev| prev - draw.health_fraction > anim_cfg.hit_damage_threshold);
        team.prev_positions.insert(draw.id.clone(), draw.position);
        team.prev_health.insert(draw.id.clone(), draw.health_fraction);
        let distance_to_player = draw.position.distance(frame.player);
        let track = team.anim_tracks.entry(draw.id.clone()).or_default();
        let _plan = plan_npc_anim(
            anim_cfg,
            &NpcAnimInput {
                role: anim_role,
                companion_anim: Some(draw.anim),
                camp_clip: None,
                aiming_at_target: false,
                just_fired: false,
                just_hit,
                velocity,
                yaw: draw.yaw,
                distance_to_camera: distance_to_player,
                on_screen: true,
            },
            track,
        );
        team.figures.push(TeamFigure {
            draw,
            model,
            order_label,
            anim_role,
            velocity,
            just_hit,
            reviving: false,
            distance_to_player,
        });
    }
}
