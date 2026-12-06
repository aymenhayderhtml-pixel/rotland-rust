//! Rapier ragdolls (R86): jointed capsules that fall, hit the ground and settle (`game_core::ragdoll`
//! decides the layout, cap and lifetime). Each ragdoll has its own collision group, so bodies of
//! two ragdolls never push each other, and its own ground mesh sampled from the terrain. Walls and props are not in
//! this world yet (the body is only stopped by its ground mesh).

use glam::{Mat4, Quat, Vec3};
use rapier3d::prelude::*;

/// One capsule of a ragdoll, in world space at spawn.
#[derive(Clone, Debug, PartialEq)]
pub struct RagdollSeg {
    pub center: Vec3,
    pub rot: Quat,
    pub half_len: f32,
    pub radius: f32,
    pub mass: f32,
    pub parent: Option<usize>,
    pub parent_anchor: Vec3,
    pub child_anchor: Vec3,
    /// Swing limit in radians (both axes).
    pub limit_rad: f32,
}

/// The ground under one ragdoll: a square grid of height samples (row-major, `size` x `size`),
/// starting at `origin` (x, z) with `cell_m` between samples. Built into a triangle mesh.
#[derive(Clone, Debug, PartialEq)]
pub struct RagdollGround {
    pub origin: [f32; 2],
    pub cell_m: f32,
    pub size: usize,
    pub heights: Vec<f32>,
}

impl RagdollGround {
    /// Triangles of the grid (two per cell), or None if the grid is too small or has no heights.
    fn mesh(&self) -> Option<(Vec<Vector>, Vec<[u32; 3]>)> {
        let n = self.size;
        if n < 2 || self.heights.len() != n * n {
            return None;
        }
        let mut verts = Vec::with_capacity(n * n);
        for j in 0..n {
            for i in 0..n {
                let x = self.origin[0] + i as f32 * self.cell_m;
                let z = self.origin[1] + j as f32 * self.cell_m;
                verts.push(Vector::new(x, self.heights[j * n + i], z));
            }
        }
        let mut tris = Vec::with_capacity((n - 1) * (n - 1) * 2);
        for j in 0..n - 1 {
            for i in 0..n - 1 {
                let a = (j * n + i) as u32;
                let b = a + 1;
                let c = a + n as u32;
                let d = c + 1;
                tris.push([a, c, b]);
                tris.push([b, c, d]);
            }
        }
        Some((verts, tris))
    }
}

/// Index of a live ragdoll in `RagdollWorld`.
pub type RagdollId = usize;

struct Ragdoll {
    bodies: Vec<RigidBodyHandle>,
    joints: Vec<ImpulseJointHandle>,
    ground: ColliderHandle,
}

/// The rapier world that holds every active ragdoll (separate from the terrain world).
pub struct RagdollWorld {
    raw: rapier3d::pipeline::PhysicsWorld,
    slots: Vec<Option<Ragdoll>>,
}

impl Default for RagdollWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl RagdollWorld {
    pub fn new() -> Self {
        let mut raw = rapier3d::pipeline::PhysicsWorld::default();
        raw.integration_parameters.dt = 1.0 / 60.0;
        Self { raw, slots: Vec::new() }
    }

    /// Number of live ragdolls.
    pub fn live(&self) -> usize {
        self.slots.iter().filter(|s| s.is_some()).count()
    }

    /// Spawns a ragdoll from world-space segments. Every body starts with `velocity`; the first
    /// segment (the pelvis) also gets the `impulse` (metres per second, applied at once).
    /// `ground` is the terrain under the body (a triangle mesh, so slopes hold it up).
    pub fn spawn(&mut self, segs: &[RagdollSeg], ground: &RagdollGround, velocity: Vec3, impulse: Vec3) -> Option<RagdollId> {
        if segs.is_empty() {
            return None;
        }
        let (verts, tris) = ground.mesh()?;
        let id = self.slots.iter().position(|s| s.is_none()).unwrap_or(self.slots.len());
        // One collision group per ragdoll, cycling over 31 bits (only same-bit ragdolls can touch).
        let bit = 1u32 << (id % 31 + 1);
        let groups = InteractionGroups::new(Group::from_bits_truncate(bit), Group::from_bits_truncate(bit), InteractionTestMode::And);

        let ground_collider = ColliderBuilder::trimesh(verts, tris).ok()?.friction(0.8).collision_groups(groups).build();
        let ground = self.raw.insert_collider(ground_collider, None);

        let mut bodies = Vec::with_capacity(segs.len());
        for (i, s) in segs.iter().enumerate() {
            let mut rb = RigidBodyBuilder::dynamic()
                .translation(Vector::new(s.center.x, s.center.y, s.center.z))
                .linvel(Vector::new(velocity.x, velocity.y, velocity.z))
                .linear_damping(0.2)
                .angular_damping(0.6)
                .build();
            rb.set_rotation(Rotation::from_xyzw(s.rot.x, s.rot.y, s.rot.z, s.rot.w), true);
            if i == 0 {
                rb.apply_impulse(Vector::new(impulse.x, impulse.y, impulse.z), true);
            }
            let handle = self.raw.insert_body(rb);
            let col = ColliderBuilder::capsule_y(s.half_len, s.radius)
                .mass(s.mass)
                .friction(0.8)
                .collision_groups(groups)
                .build();
            self.raw.colliders.insert_with_parent(col, handle, &mut self.raw.bodies);
            bodies.push(handle);
        }

        let mut joints = Vec::new();
        for (i, s) in segs.iter().enumerate() {
            let Some(p) = s.parent else { continue };
            let limit = s.limit_rad;
            let joint = SphericalJointBuilder::new()
                .local_anchor1(Vector::new(s.parent_anchor.x, s.parent_anchor.y, s.parent_anchor.z))
                .local_anchor2(Vector::new(s.child_anchor.x, s.child_anchor.y, s.child_anchor.z))
                .limits(JointAxis::AngX, [-limit, limit])
                .limits(JointAxis::AngY, [-limit, limit])
                .limits(JointAxis::AngZ, [-limit, limit])
                .build();
            joints.push(self.raw.impulse_joints.insert(bodies[p], bodies[i], joint, true));
        }

        let ragdoll = Ragdoll { bodies, joints, ground };
        if id == self.slots.len() {
            self.slots.push(Some(ragdoll));
        } else {
            self.slots[id] = Some(ragdoll);
        }
        Some(id)
    }

    /// Advances every ragdoll by `dt` seconds (one rapier step, fixed step size is set by the caller).
    pub fn step(&mut self, dt: f32) {
        if self.live() == 0 {
            return;
        }
        self.raw.integration_parameters.dt = dt.clamp(1.0 / 240.0, 1.0 / 20.0);
        self.raw.step();
    }

    /// World matrix of every segment of ragdoll `id`, in segment order.
    pub fn segment_matrices(&self, id: RagdollId) -> Vec<Mat4> {
        let Some(Some(r)) = self.slots.get(id) else {
            return Vec::new();
        };
        r.bodies
            .iter()
            .filter_map(|h| self.raw.bodies.get(*h))
            .map(|b| {
                let t = b.translation();
                let q = *b.rotation();
                Mat4::from_rotation_translation(Quat::from_xyzw(q.x, q.y, q.z, q.w), Vec3::new(t.x, t.y, t.z))
            })
            .collect()
    }

    /// Fastest body speed (m/s) of ragdoll `id`. Zero for an unknown id.
    pub fn max_speed(&self, id: RagdollId) -> f32 {
        let Some(Some(r)) = self.slots.get(id) else {
            return 0.0;
        };
        r.bodies
            .iter()
            .filter_map(|h| self.raw.bodies.get(*h))
            .map(|b| {
                let v = b.linvel();
                Vec3::new(v.x, v.y, v.z).length()
            })
            .fold(0.0, f32::max)
    }

    /// Removes ragdoll `id` and its bodies, joints and ground. Its slot can be reused.
    pub fn remove(&mut self, id: RagdollId) -> bool {
        let Some(slot) = self.slots.get_mut(id) else {
            return false;
        };
        let Some(r) = slot.take() else {
            return false;
        };
        for j in r.joints {
            self.raw.impulse_joints.remove(j, true);
        }
        for h in r.bodies {
            self.raw.bodies.remove(
                h,
                &mut self.raw.islands,
                &mut self.raw.colliders,
                &mut self.raw.impulse_joints,
                &mut self.raw.multibody_joints,
                &mut self.raw.soft_bodies,
                true,
            );
        }
        self.raw.colliders.remove(r.ground, &mut self.raw.islands, &mut self.raw.bodies, &mut self.raw.soft_bodies, true);
        true
    }
}
