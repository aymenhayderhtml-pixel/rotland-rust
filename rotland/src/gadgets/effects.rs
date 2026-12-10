//! Applying gadget events in the game: smoke puffs, flare light, lures, trap snaps and C4
//! blasts, plus drawing the placed gadgets.

use engine::render::SpotLight;
use game::gadgets::{GadgetEvent, GadgetTarget};
use glam::Vec3;

use crate::app::state::{ActorsState, RenderState, WorldState};
use crate::props::{Placed, PropLibrary};

use super::play::GadgetsPlay;

impl GadgetsPlay {
    /// Ticks the placed gadgets, applies what they did and refreshes the smoke sight factor.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn tick_effects(
        &mut self,
        cfg: &game::gadgets::GadgetsConfigData,
        dt: f32,
        render: &mut RenderState,
        world: &WorldState,
        actors: &mut ActorsState,
        audio: &mut Option<audio::Audio>,
    ) {
        self.lights.clear();
        let player = actors.player;
        // Only zombies near the player are fed to the gadgets: the rest cost nothing.
        let targets: Vec<GadgetTarget> = actors
            .zombies
            .as_ref()
            .map(|z| {
                z.list
                    .iter()
                    .filter(|q| {
                        !q.health.is_dead() && q.position.distance(player) <= cfg.active_range_m
                    })
                    .map(|q| GadgetTarget {
                        id: q.id,
                        position: q.position,
                    })
                    .collect()
            })
            .unwrap_or_default();
        let events = self.gadgets.tick(cfg, dt, &targets);
        for event in events {
            self.apply_event(event, render, world, actors, audio);
        }
        self.smoke_on_player = self.gadgets.smoke_covers(player + Vec3::Y * 1.2);
    }

    /// Applies one gadget event to the world.
    pub(super) fn apply_event(
        &mut self,
        event: GadgetEvent,
        render: &mut RenderState,
        world: &WorldState,
        actors: &mut ActorsState,
        audio: &mut Option<audio::Audio>,
    ) {
        match event {
            GadgetEvent::Smoke { position, puff, .. } => {
                if puff {
                    render
                        .particle_fx
                        .on_puff("campfireSmoke", position + Vec3::Y * 0.4, Vec3::Y);
                }
            }
            GadgetEvent::Flare {
                position,
                light_radius,
            } => {
                self.lights.push(flare_light(position, light_radius));
            }
            GadgetEvent::Lure { position, radius } => {
                if let Some(combat) = actors.combat.as_mut() {
                    combat.noises.push(game::zombie::Noise { position, radius });
                }
                if let Some(z) = actors.zombies.as_mut() {
                    for q in z
                        .list
                        .iter_mut()
                        .filter(|q| !q.health.is_dead() && q.position.distance(position) <= radius)
                    {
                        q.brain.alert_chase(position);
                    }
                }
                render
                    .particle_fx
                    .on_puff("muzzleSpark", position + Vec3::Y * 0.3, Vec3::Y);
            }
            GadgetEvent::DecoyPop { position, radius } => {
                if let Some(combat) = actors.combat.as_mut() {
                    combat.noises.push(game::zombie::Noise { position, radius });
                }
                render
                    .particle_fx
                    .on_puff("impactSpark", position + Vec3::Y * 0.2, Vec3::Y);
            }
            GadgetEvent::TrapSnap {
                zombie,
                position,
                damage,
                hold_seconds,
                ..
            } => {
                if let Some(z) = actors.zombies.as_mut() {
                    if damage > 0.0 {
                        z.hit_unclaimed(zombie, game::DamageInfo::new(damage), Vec3::ZERO);
                    }
                    if hold_seconds > 0.0
                        && let Some(q) = z
                            .list
                            .iter_mut()
                            .find(|q| q.id == zombie && !q.health.is_dead())
                    {
                        q.brain.stagger_for(hold_seconds);
                    }
                }
                render
                    .particle_fx
                    .on_puff("impactDustGround", position, Vec3::Y);
            }
            GadgetEvent::Explosion {
                position,
                radius,
                max_damage,
                min_edge_frac,
                knockback,
                noise_radius,
            } => self.blast(
                position,
                radius,
                max_damage,
                min_edge_frac,
                knockback,
                noise_radius,
                render,
                world,
                actors,
                audio,
            ),
            GadgetEvent::Done { .. } => {}
        }
    }

    /// The grenade explosion, with the C4 numbers: damage, knockback, noise, fire and light.
    #[allow(clippy::too_many_arguments)]
    fn blast(
        &self,
        pos: Vec3,
        radius: f32,
        max_damage: f32,
        min_edge_frac: f32,
        knockback: f32,
        noise_radius: f32,
        render: &mut RenderState,
        world: &WorldState,
        actors: &mut ActorsState,
        audio: &mut Option<audio::Audio>,
    ) {
        crate::explosion_view::ExplosionView::spawn(&mut render.explosion_view, pos, radius);
        if let Some(wg) = world.world_gen.as_deref() {
            render.wet.fire.ignite_blast(pos, wg);
        }
        let cfg = game::grenade::GrenadeConfig {
            blast_radius: radius,
            max_damage,
            min_edge_frac,
            knockback,
            ..Default::default()
        };
        let is_blocked = |from: Vec3, to: Vec3| {
            let delta = to - from;
            let dist = delta.length();
            dist > 1e-4 && world.physics.raycast(from, delta / dist, dist).is_some()
        };
        if let (Some(zombies), Some(combat)) = (actors.zombies.as_mut(), actors.combat.as_mut()) {
            let targets: Vec<(u64, Vec3)> = zombies
                .list
                .iter()
                .filter(|z| !z.health.is_dead())
                .map(|z| (z.id, z.position + Vec3::Y))
                .collect();
            let hits = game::grenade::compute_explosion_hits(pos, &cfg, &targets, is_blocked);
            for hit in hits {
                let dir = hit.knockback.normalize_or_zero();
                let dmg = game::DamageInfo {
                    amount: hit.damage,
                    source: Some(1),
                    hit_point: pos,
                    direction: dir,
                    damage_type: "explosion".to_string(),
                    headshot: false,
                    leg_hit: false,
                };
                if zombies.hit(hit.target_id, dmg, hit.knockback) {
                    combat.kills += 1;
                }
            }
            combat.noises.push(game::zombie::Noise {
                position: pos,
                radius: noise_radius,
            });
        }
        if let (Some(p), Some(combat)) = (actors.player_ctrl.as_ref(), actors.combat.as_mut()) {
            let player_center = p.position + Vec3::Y;
            let dist = player_center.distance(pos);
            if dist <= radius && !is_blocked(pos + Vec3::Y * 0.1, player_center) {
                let dmg = game::grenade::compute_explosion_damage(
                    dist,
                    radius,
                    max_damage,
                    min_edge_frac,
                );
                let now = actors.downed.last_play_time();
                let ev = combat.take_damage_with_downed(
                    &[dmg],
                    &mut actors.downed.machine,
                    now,
                    false,
                );
                if ev.died
                    && let Some(pv) = actors.player_visual.as_mut()
                {
                    pv.animator.play_die();
                }
            }
        }
        if let Some(a) = audio.as_mut() {
            a.event("explosion", Some(pos));
        }
    }

    /// Emits `Placed` instances for the gadgets in the world and the throwables in flight.
    pub fn fill_render_instances(
        &self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
        out: &mut Vec<Placed>,
    ) {
        let Some(cfg) = &self.cfg else {
            return;
        };
        for g in &self.gadgets.list {
            let Some(def) = cfg.kinds.get(&g.kind) else {
                continue;
            };
            if let Some(slot) = library.get(device, pack, &def.model, false) {
                out.push(library.place(slot, g.position, g.yaw, 1.0));
            }
        }
        for f in &self.gadgets.flying {
            let Some(def) = cfg.kinds.get(&f.kind) else {
                continue;
            };
            if let Some(slot) = library.get(device, pack, &def.model, false) {
                out.push(library.place(slot, f.grenade.position, 0.0, 1.0));
            }
        }
    }
}

/// A warm downward light for a burning flare.
fn flare_light(position: Vec3, range: f32) -> SpotLight {
    SpotLight {
        position: position + Vec3::Y * 0.6,
        direction: Vec3::NEG_Y,
        range,
        angle_deg: 180.0, // omni: the small-light shader treats 180 degrees as a point light
        color: Vec3::new(1.0, 0.35, 0.18),
        energy: 1.4,
    }
}
