//! Gadget timers and radii: what each placed gadget does this tick, and the blast math.

use glam::Vec3;

use super::config::{GadgetEffect, GadgetsConfigData};
use super::state::{GadgetTarget, Gadgets};

/// What one gadget did this tick, for the game to apply to the world.
#[derive(Clone, Debug, PartialEq)]
pub enum GadgetEvent {
    /// A smoke cloud is up (and maybe wants a new puff drawn).
    Smoke {
        position: Vec3,
        radius: f32,
        remaining: f32,
        puff: bool,
    },
    /// A flare is burning on the ground.
    Flare {
        position: Vec3,
        light_radius: f32,
    },
    /// A pulse of noise that pulls zombies toward a spot.
    Lure {
        position: Vec3,
        radius: f32,
    },
    /// The decoy popped at the end of its life.
    DecoyPop {
        position: Vec3,
        radius: f32,
    },
    /// A bear trap snapped on a zombie.
    TrapSnap {
        gadget: u64,
        zombie: u64,
        position: Vec3,
        damage: f32,
        hold_seconds: f32,
    },
    /// A C4 charge went off.
    Explosion {
        position: Vec3,
        radius: f32,
        max_damage: f32,
        min_edge_frac: f32,
        knockback: f32,
        noise_radius: f32,
    },
    /// A gadget is spent and left the world.
    Done {
        gadget: u64,
        kind: String,
    },
}

/// True when `point` is within `radius` of `at`.
pub fn in_radius(at: Vec3, point: Vec3, radius: f32) -> bool {
    radius > 0.0 && at.distance_squared(point) <= radius * radius
}

/// The nearest target inside `radius` of `at`.
pub fn nearest_target(targets: &[GadgetTarget], at: Vec3, radius: f32) -> Option<GadgetTarget> {
    let mut best: Option<(GadgetTarget, f32)> = None;
    for target in targets {
        let d = target.position.distance_squared(at);
        if d <= radius * radius && best.is_none_or(|(_, bd)| d < bd) {
            best = Some((*target, d));
        }
    }
    best.map(|(target, _)| target)
}

/// Linear blast damage: `max_damage` at the centre down to `max_damage * min_edge_frac`
/// at `radius`, and 0 outside it.
pub fn blast_damage(dist: f32, radius: f32, max_damage: f32, min_edge_frac: f32) -> f32 {
    if radius <= 0.0 || dist > radius {
        return 0.0;
    }
    let t = (dist / radius).clamp(0.0, 1.0);
    let frac = 1.0 - t * (1.0 - min_edge_frac);
    max_damage * frac
}

impl Gadgets {
    /// Steps every placed gadget for `dt` seconds against the targets.
    /// Spent gadgets are dropped from the list.
    pub fn tick(
        &mut self,
        cfg: &GadgetsConfigData,
        dt: f32,
        targets: &[GadgetTarget],
    ) -> Vec<GadgetEvent> {
        let dt = dt.max(0.0);
        let mut events = Vec::new();
        let mut kept = Vec::with_capacity(self.list.len());
        for mut g in self.list.drain(..) {
            let Some(def) = cfg.kinds.get(&g.kind) else {
                continue;
            };
            // C4 never times out: it waits for the detonator (`detonate_all`).
            if g.effect == GadgetEffect::C4 {
                kept.push(g);
                continue;
            }
            // A bear trap waits, snaps once, holds its zombie, then is spent.
            if g.effect == GadgetEffect::BearTrap {
                if !g.triggered {
                    if let Some(t) = nearest_target(targets, g.position, g.radius_m) {
                        g.triggered = true;
                        g.held_zombie = Some(t.id);
                        g.hold_left = def.hold_seconds;
                        events.push(GadgetEvent::TrapSnap {
                            gadget: g.id,
                            zombie: t.id,
                            position: g.position,
                            damage: def.damage,
                            hold_seconds: def.hold_seconds,
                        });
                    }
                } else {
                    g.hold_left -= dt;
                    if g.hold_left <= 0.0 {
                        events.push(GadgetEvent::Done {
                            gadget: g.id,
                            kind: g.kind.clone(),
                        });
                        continue;
                    }
                }
                kept.push(g);
                continue;
            }
            g.seconds_left -= dt;
            g.pulse_timer -= dt;
            let pulse = g.pulse_timer <= 0.0;
            if pulse {
                g.pulse_timer = def.pulse_every_s.max(0.01);
            }
            match g.effect {
                GadgetEffect::Smoke => events.push(GadgetEvent::Smoke {
                    position: g.position,
                    radius: g.radius_m,
                    remaining: g.seconds_left.max(0.0),
                    puff: pulse,
                }),
                GadgetEffect::Flare => {
                    events.push(GadgetEvent::Flare {
                        position: g.position,
                        light_radius: def.light_radius_m,
                    });
                    if pulse {
                        events.push(GadgetEvent::Lure {
                            position: g.position,
                            radius: def.lure_radius_m,
                        });
                    }
                }
                GadgetEffect::Decoy if pulse => {
                    events.push(GadgetEvent::Lure {
                        position: g.position,
                        radius: def.lure_radius_m,
                    });
                }
                _ => {}
            }
            if g.seconds_left <= 0.0 {
                if g.effect == GadgetEffect::Decoy {
                    events.push(GadgetEvent::DecoyPop {
                        position: g.position,
                        radius: g.radius_m,
                    });
                }
                events.push(GadgetEvent::Done {
                    gadget: g.id,
                    kind: g.kind.clone(),
                });
            } else {
                kept.push(g);
            }
        }
        self.list = kept;
        events
    }

    /// Blows up every placed C4 charge. Returns the explosions to apply.
    pub fn detonate_all(&mut self, cfg: &GadgetsConfigData) -> Vec<GadgetEvent> {
        let mut events = Vec::new();
        let mut kept = Vec::with_capacity(self.list.len());
        for g in self.list.drain(..) {
            if g.effect != GadgetEffect::C4 {
                kept.push(g);
                continue;
            }
            let Some(def) = cfg.kinds.get(&g.kind) else {
                continue;
            };
            events.push(GadgetEvent::Explosion {
                position: g.position,
                radius: def.blast_radius_m,
                max_damage: def.max_damage,
                min_edge_frac: def.min_edge_frac,
                knockback: def.knockback,
                noise_radius: def.noise_radius_m,
            });
            events.push(GadgetEvent::Done {
                gadget: g.id,
                kind: g.kind.clone(),
            });
        }
        self.list = kept;
        events
    }
}
