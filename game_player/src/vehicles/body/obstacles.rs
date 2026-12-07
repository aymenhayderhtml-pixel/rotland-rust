use super::*;

impl CarBody {
    /// Pushes the body out of static obstacles at bumper and cabin height with ring sweeps.
    /// Records impact speed in `last_impact_speed`, reflects the into-wall velocity,
    /// scrapes tangential motion, and nudges the car off-center in a crash.
    // new: DECISIONS 2026-12-07 (v2.0.1 audit: obstacle pushout ring geometry and crash response)
    pub(super) fn pushout_obstacles(&mut self, com_world: Vec3, physics: &PhysicsWorld) {
        let bumper_origin = self.position + self.rotation * Vec3::new(0.0, 0.62, 0.0);
        let roof_origin = self.position + self.rotation * Vec3::new(0.0, 1.38, 0.0);

        // Bumper level: nose, tail, flanks, corners, front-mid flanks
        let bumper_points = [
            Vec3::new(0.0, 0.0, -2.02),
            Vec3::new(0.0, 0.0, 2.02),
            Vec3::new(-0.88, 0.0, 0.0),
            Vec3::new(0.88, 0.0, 0.0),
            Vec3::new(-0.84, 0.0, -1.96),
            Vec3::new(0.84, 0.0, -1.96),
            Vec3::new(-0.84, 0.0, 1.96),
            Vec3::new(0.84, 0.0, 1.96),
            Vec3::new(-0.86, 0.0, -0.95),
            Vec3::new(0.86, 0.0, -0.95),
        ];
        // Cabin/roof level: four corners of the greenhouse
        let roof_points = [
            Vec3::new(-0.70, 0.0, -1.55),
            Vec3::new(0.70, 0.0, -1.55),
            Vec3::new(-0.70, 0.0, 1.65),
            Vec3::new(0.70, 0.0, 1.65),
        ];

        for (origin, points) in [(bumper_origin, &bumper_points[..]), (roof_origin, &roof_points[..])] {
            for &local_pt in points {
                let world_target = origin + self.rotation * local_pt;
                let delta = world_target - origin;
                let dist = delta.length();
                if dist < 1e-4 {
                    continue;
                }
                let dir = delta / dist;
                // Ground and slopes (normal pointing up) are the wheels' job, not walls: driving up a hill
                // must not count as hitting one
                if let Some(hit) = physics.raycast_except(origin, dir, dist, self.self_tag) {
                    if hit.normal.y >= 0.6 {
                        continue;
                    }
                    let penetration = dist - hit.distance;
                    if penetration <= 0.001 {
                        continue;
                    }
                    self.position += hit.normal * penetration;
                    // Into-wall velocity (positive when heading into the obstacle)
                    let v_into = -self.linear_velocity.dot(hit.normal);
                    if v_into > 0.0 {
                        self.last_impact_speed = self.last_impact_speed.max(v_into);
                        self.linear_velocity += hit.normal * (v_into * 1.18);
                        // Scrape friction along the wall's tangent
                        let tangent = self.linear_velocity - hit.normal * self.linear_velocity.dot(hit.normal);
                        self.linear_velocity -= tangent * 0.10;
                        // Subtle off-center yaw deflection in a crash
                        let yaw_kick = (world_target - com_world).cross(hit.normal * v_into).y * 0.14;
                        self.angular_velocity.y += yaw_kick.clamp(-2.5, 2.5);
                    }
                }
            }
        }
    }
}
