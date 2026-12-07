use engine::render::SkinInstance;
use glam::{Mat4, Vec3};

use super::markers::{CarMarkers, SmokeKind};

/// One active puff in the smoke pool.
#[derive(Clone, Copy, Debug)]
struct Puff {
    kind: SmokeKind,
    pos: Vec3,
    vel: Vec3,
    age: f32,
    lifetime: f32,
    base_scale: f32,
    /// Y-axis spin rate over the puff's life (from the spawn jitter).
    spin: f32,
}

/// Spawn accumulators so fractional emit rates become whole puffs smoothly.
#[derive(Clone, Copy, Default)]
struct EmitAcc {
    exhaust: f32,
    steam: f32,
    dark: f32,
    ember: f32,
}

/// xorshift64* — deterministic, fast, good enough for smoke jitter.
struct Rng(u64);

impl Rng {
    fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        // 26 highest bits mapped into [0, 1)
        (x >> 38) as f32 / 67_108_864.0
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next_f32()
    }
}

const MAX_PUFFS: usize = 96;

/// Pooled exhaust and damage smoke for all cars (capped, no per-frame allocation growth).
pub struct CarSmokeSystem {
    puffs: Vec<Puff>,
    emit: std::collections::HashMap<String, EmitAcc>,
    rng: Rng,
}

impl Default for CarSmokeSystem {
    fn default() -> Self {
        Self { puffs: Vec::with_capacity(MAX_PUFFS), emit: std::collections::HashMap::new(), rng: Rng(0x9E37_79B9_7F4A_7C15) }
    }
}

impl CarSmokeSystem {
    pub fn clear(&mut self) {
        self.puffs.clear();
        self.emit.clear();
    }

    pub fn is_active(&self) -> bool {
        !self.puffs.is_empty()
    }

    pub fn update(&mut self, dt: f32, cars: &[game::CarDrawState], markers: &CarMarkers) {
        // Advance and drop expired puffs
        let mut i = 0;
        while i < self.puffs.len() {
            let p = &mut self.puffs[i];
            p.age += dt;
            if p.age >= p.lifetime {
                self.puffs.swap_remove(i);
                continue;
            }
            p.pos += p.vel * dt;
            p.vel.y += 0.35 * dt;
            let drag = (1.0 - 1.4 * dt).max(0.0);
            p.vel *= drag;
            i += 1;
        }

        for car in cars {
            let mut acc = *self.emit.get(&car.id).unwrap_or(&EmitAcc::default());
            let can_spawn = |system: &Self, need: usize| system.puffs.len() + need < MAX_PUFFS;

            let spawn = |system: &mut Self, kind: SmokeKind, at: Vec3, vel: Vec3, base_scale: f32, lifetime: f32| {
                if system.puffs.len() >= MAX_PUFFS {
                    return;
                }
                let spin = system.rng.range(-1.5, 1.5);
                system.puffs.push(Puff { kind, pos: at, vel, age: 0.0, lifetime, base_scale, spin });
            };

            // Exhaust: only when the engine runs; rate follows engine rpm
            if car.engine_on {
                acc.exhaust += (3.5 + 8.0 * car.engine_rpm) * dt;
                while acc.exhaust >= 1.0 {
                    acc.exhaust -= 1.0;
                    if !can_spawn(self, 1) {
                        acc.exhaust = acc.exhaust.min(0.0);
                        break;
                    }
                    let rear = car.world_matrix.transform_vector3(Vec3::Z).normalize_or_zero();
                    let at = car.world_matrix.transform_point3(markers.exhaust);
                    let vel = rear * self.rng.range(0.6, 1.0)
                        + Vec3::Y * self.rng.range(0.4, 0.7)
                        + Vec3::new(self.rng.range(-0.06, 0.06), 0.0, self.rng.range(-0.06, 0.06));
                    spawn(self, SmokeKind::Light, at, vel, 0.07, 0.75);
                }
            }

            // Engine damage: rising smoke (steam, then dark smoke + embers)
            if car.health_fraction < 0.55 {
                let at = car.world_matrix.transform_point3(markers.hood_smoke);
                if car.is_wrecked || car.health_fraction < 0.28 {
                    acc.dark += 8.0 * dt;
                    while acc.dark >= 1.0 {
                        acc.dark -= 1.0;
                        if !can_spawn(self, 1) {
                            acc.dark = acc.dark.min(0.0);
                            break;
                        }
                        let vel = Vec3::Y * self.rng.range(0.9, 1.4)
                            + Vec3::new(self.rng.range(-0.15, 0.15), 0.0, self.rng.range(-0.15, 0.15));
                        spawn(self, SmokeKind::Dark, at, vel, 0.15, 1.5);
                    }
                    acc.ember += 2.5 * dt;
                    while acc.ember >= 1.0 {
                        acc.ember -= 1.0;
                        if !can_spawn(self, 1) {
                            acc.ember = acc.ember.min(0.0);
                            break;
                        }
                        let vel = Vec3::Y * self.rng.range(1.4, 2.1)
                            + Vec3::new(self.rng.range(-0.35, 0.35), 0.0, self.rng.range(-0.35, 0.35));
                        spawn(self, SmokeKind::Ember, at, vel, 0.045, 0.65);
                    }
                } else {
                    acc.steam += 4.0 * dt;
                    while acc.steam >= 1.0 {
                        acc.steam -= 1.0;
                        if !can_spawn(self, 1) {
                            acc.steam = acc.steam.min(0.0);
                            break;
                        }
                        let vel = Vec3::Y * self.rng.range(0.7, 1.1)
                            + Vec3::new(self.rng.range(-0.1, 0.1), 0.0, self.rng.range(-0.1, 0.1));
                        spawn(self, SmokeKind::Light, at, vel, 0.11, 1.2);
                    }
                }
            }

            self.emit.insert(car.id.clone(), acc);
        }
    }

    /// Instances for the three smoke/ember meshes (bone 0), grouped light / dark / ember.
    /// Scale envelope: smooth grow then fade, with eased steps (no hard edges).
    pub fn instances(&self) -> (Vec<SkinInstance>, Vec<SkinInstance>, Vec<SkinInstance>) {
        let mut light = Vec::new();
        let mut dark = Vec::new();
        let mut ember = Vec::new();
        for p in &self.puffs {
            let t = (p.age / p.lifetime).clamp(0.0, 1.0);
            let grow = world::math::smooth_step(0.0, 0.18, t);
            let fade = 1.0 - world::math::smooth_step(0.55, 1.0, t);
            let scale = p.base_scale * (0.5 + 1.6 * grow) * (0.35 + 0.65 * fade);
            let matrix = Mat4::from_translation(p.pos)
                * Mat4::from_rotation_y(p.age * p.spin)
                * Mat4::from_scale(Vec3::splat(scale));
            let instance = SkinInstance::new(matrix, 0);
            match p.kind {
                SmokeKind::Light => light.push(instance),
                SmokeKind::Dark => dark.push(instance),
                SmokeKind::Ember => ember.push(instance),
            }
        }
        (light, dark, ember)
    }
}
