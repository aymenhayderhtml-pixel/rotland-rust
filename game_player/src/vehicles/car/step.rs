//! Control, crash, drive-state, door and engine-noise pieces of one car step.

use super::*;

impl Car {
    pub(super) fn apply_controls(
        &mut self,
        input: Option<&CarInput>,
        cfg: &VehicleConfigData,
        events: &mut CarStepEvents,
    ) {
        if !self.driven {
            self.controls.clear();
            self.controls.handbrake = true;
        } else if let Some(inp) = input {
            self.controls = inp.to_controls();
            if inp.lights_toggle {
                let current = self.manual_lights.unwrap_or(self.lights_on);
                self.manual_lights = Some(!current);
            }
            if inp.horn {
                events.honk = true;
                events.noise_made = Some((self.body.position, cfg.horn_radius));
            }
            // Flip recovery: right an overturned vehicle in place while barely moving
            if inp.flip_recover && self.body.is_flipped() && self.speed_kmh() < 15.0 {
                self.body.recover_flip();
                events.flip_recovered = true;
            }
        }
    }

    pub(super) fn apply_crash(&mut self, cfg: &VehicleConfigData, events: &mut CarStepEvents) {
        // Crash: a hard obstacle impact (from the obstacle sweep) damages the car and is heard
        let impact = self.body.last_impact_speed;
        if impact > 4.5 {
            events.crash_intensity = ((impact - 4.5) / 14.0).clamp(0.15, 1.0);
            self.condition.damage((impact - 4.5) * 4.5);
            events.noise_made = Some((self.body.position, cfg.horn_radius));
        }
    }

    pub(super) fn update_drive_state(&mut self, dt: f32, engine_on: bool) -> f32 {
        let fwd_speed = self.forward_speed();
        let opposing = (self.controls.throttle > 0.0 && fwd_speed < -0.4)
            || (self.controls.throttle < 0.0 && fwd_speed > 0.4);
        self.braking = self.driven
            && (self.controls.brake > 0.05 || opposing || (self.controls.handbrake && fwd_speed.abs() > 0.8));
        self.reversing = engine_on
            && (fwd_speed < -0.35 || (self.controls.throttle < -0.1 && fwd_speed <= 0.2));
        for spin in &mut self.spin {
            *spin += fwd_speed * dt / VISUAL_WHEEL_RADIUS;
        }
        fwd_speed
    }

    pub(super) fn update_doors(&mut self, dt: f32, fwd_speed: f32) {
        // Driver door: swings open when getting in/out, then shuts (closes early once driving off)
        if self.door_hold_timer > 0.0 {
            if self.driven && fwd_speed.abs() > 1.5 {
                self.door_hold_timer = 0.0;
            } else {
                self.door_hold_timer = (self.door_hold_timer - dt).max(0.0);
            }
        }
        let door_target = if self.door_hold_timer > 0.0 { 1.0 } else { 0.0 };
        let door_rate = if door_target > self.door_open { 6.5 } else { 4.5 };
        self.door_open += (door_target - self.door_open) * (dt * door_rate).min(1.0);

        // Tailgate: opens for the trunk screen, and can never be open while driving
        if self.driven {
            self.trunk_target_open = false;
        }
        let trunk_target = if self.trunk_target_open { 1.0 } else { 0.0 };
        self.trunk_open += (trunk_target - self.trunk_open) * (dt * 5.0).min(1.0);
    }

    pub(super) fn update_engine_noise(&mut self, dt: f32, cfg: &VehicleConfigData, events: &mut CarStepEvents) {
        self.noise_timer -= dt;
        if self.noise_timer <= 0.0 {
            self.noise_timer = NOISE_INTERVAL;
            let load = self.controls.throttle.abs();
            let radius = cfg.noise_radius_idle + (cfg.noise_radius_full - cfg.noise_radius_idle) * load;
            if events.noise_made.is_none() {
                events.noise_made = Some((self.body.position, radius));
            }
        }
        let load = self.controls.throttle.abs();
        events.engine_rpm = (0.5 * (self.speed_kmh() / cfg.top_speed_kmh).clamp(0.0, 1.0) + 0.5 * load).clamp(0.0, 1.0);
    }
}
