physics/examples/bench25.rs

physics/src/lib.rs

physics/src/mover.rs
pub struct CharacterMover { radius: f32, height: f32, max_floor_angle: f32, floor_snap_length: f32, max_step_height: f32, offset: f32 } // Kinematic capsule controller providing Godot-like `move_and_slide` behaviour.
CharacterMover::new(radius: f32, height: f32) -> Self // Create a new CharacterMover with custom capsule radius and height.
CharacterMover::move_and_slide(&self, world: &PhysicsWorld, position: Vec3, mut velocity: Vec3, dt: f32,) -> MoveResult // Moves the character along `velocity * dt`, sliding along walls and climbing walkable slopes.

physics/src/ragdoll.rs
pub struct RagdollSeg { center: Vec3, rot: Quat, half_len: f32, radius: f32, mass: f32, parent: Option<usize>, parent_anchor: Vec3, child_anchor: Vec3, limit_rad: f32 } // One capsule of a ragdoll, in world space at spawn.
pub struct RagdollGround { origin: [f32; 2], cell_m: f32, size: usize, heights: Vec<f32> } // The ground under one ragdoll: a square grid of height samples (row-major, `size` x `size`),
pub struct RagdollWorld { raw: rapier3d::pipeline::PhysicsWorld, slots: Vec<Option<Ragdoll>> } // The rapier world that holds every active ragdoll (separate from the terrain world).
RagdollWorld::new() -> Self
RagdollWorld::live(&self) -> usize // Number of live ragdolls.
RagdollWorld::spawn(&mut self, segs: &[RagdollSeg], ground: &RagdollGround, velocity: Vec3, impulse: Vec3) -> Option<RagdollId> // Spawns a ragdoll from world-space segments. Every body starts with `velocity`; the first
RagdollWorld::step(&mut self, dt: f32) // Advances every ragdoll by `dt` seconds (one rapier step, fixed step size is set by the caller).
RagdollWorld::segment_matrices(&self, id: RagdollId) -> Vec<Mat4> // World matrix of every segment of ragdoll `id`, in segment order.
RagdollWorld::max_speed(&self, id: RagdollId) -> f32 // Fastest body speed (m/s) of ragdoll `id`. Zero for an unknown id.
RagdollWorld::remove(&mut self, id: RagdollId) -> bool // Removes ragdoll `id` and its bodies, joints and ground. Its slot can be reused.

physics/src/types.rs
pub const GROUP_WORLD: Group // Collision group for static world objects (terrain chunks, rocks, trees, buildings).
pub const GROUP_CHARACTER: Group // Collision group for characters (player, zombies, NPCs). Characters do not collide with each other.
pub struct Hit { point: Vec3, normal: Vec3, distance: f32 } // Result of a raycast against the physics world.
pub struct MoveResult { position: Vec3, velocity: Vec3, on_floor: bool, floor_normal: Vec3 } // Result of character movement after sliding against obstacles and floor.

physics/src/world.rs
pub const CHUNK_SIZE: f32 // Dimensions of world chunks, matching `world::WorldGenerator`.
pub const CHUNK_CELL: f32
pub const CHUNK_SAMPLES: usize
pub const CHUNK_CELLS: usize
pub struct PhysicsWorld { raw: rapier3d::pipeline::PhysicsWorld } // Physics simulation world managing static terrain, static props/buildings, and scene queries.
PhysicsWorld::new() -> Self // Create a new, empty physics world.
PhysicsWorld::update_broad_phase(&mut self) // Refresh broad-phase and narrow-phase structures so queries immediately see changes.

physics/src/world/ground.rs
PhysicsWorld::add_ground_chunk(&mut self, coord: IVec2, heights: &[f32]) -> ColliderHandle // Add collision for one ground chunk using a trimesh matching the exact rendered triangles.
PhysicsWorld::add_ground_chunk_deferred(&mut self, coord: IVec2, heights: &[f32]) -> ColliderHandle // Add collision for one ground chunk without refreshing the broad-phase yet.
PhysicsWorld::add_ground_chunk_with_holes_deferred(&mut self, coord: IVec2, heights: &[f32], holes: &[bool],) -> ColliderHandle // Like `add_ground_chunk_deferred`, but skips the two triangles of every cut cell.

physics/src/world/groups.rs

physics/src/world/nav.rs
pub struct StaticNavShape { vertices: Vec<[f32; 3]>, triangles: Vec<[u32; 3]>, walkable_surface: bool } // Static world shape extracted directly from `PhysicsWorld` for navmesh rasterization (R48 lesson: single source of truth).
PhysicsWorld::collect_static_nav_shapes(&self, min_x: f32, min_z: f32, max_x: f32, max_z: f32, skip_handles: &std::collections::HashSet<ColliderHandle>,) -> Vec<StaticNavShape> // Collects all non-heightfield static colliders overlapping `[min_x..max_x, min_z..max_z]`,

physics/src/world/query.rs
PhysicsWorld::remove(&mut self, handle: ColliderHandle) -> bool // Remove a collider by handle. Returns true if removed, false if handle was invalid.
PhysicsWorld::remove_deferred(&mut self, handle: ColliderHandle) -> bool // Remove a collider by handle without refreshing the broad-phase yet.
PhysicsWorld::collider_count(&self) -> usize // Number of active colliders in the physics world.
PhysicsWorld::is_empty(&self) -> bool // True if there are no colliders in the world.
PhysicsWorld::ground_height(&self, x: f32, z: f32) -> Option<f32> // Cast a ray down from above to find the ground height at (x, z).
PhysicsWorld::raycast(&self, origin: Vec3, dir: Vec3, max_distance: f32) -> Option<Hit> // General raycast against static world geometry.
PhysicsWorld::raycast_except(&self, origin: Vec3, dir: Vec3, max_distance: f32, skip_tag: u128) -> Option<Hit> // Raycast that ignores colliders added with this tag (0 ignores nothing).

physics/src/world/statics.rs
PhysicsWorld::add_static(&mut self, colliders: &[Vec<[f32 // Add a placed static model (props, rocks, trees, buildings) with convex colliders.
PhysicsWorld::add_static_deferred(&mut self, colliders: &[Vec<[f32 // Like `add_static`, without refreshing the broad-phase yet.
PhysicsWorld::add_static_tagged(&mut self, colliders: &[Vec<[f32 // Like `add_static`, with a tag (non-zero) that `raycast_except` can skip: a parked car's box
PhysicsWorld::add_static_trimesh_deferred(&mut self, vertices: Vec<[f32 // A static triangle mesh (mine cave rock) with the ground's collision groups. Returns an invalid
PhysicsWorld::add_static_tagged_deferred(&mut self, colliders: &[Vec<[f32 // Like `add_static_tagged`, without refreshing the broad-phase yet.
PhysicsWorld::add_static_compound_deferred<'a, I>(&mut self, items: I) -> ColliderHandle where I: IntoIterator<Item = (&'a [Vec<[f32 // Combine multiple placed static models into a single compound collider, without refreshing
