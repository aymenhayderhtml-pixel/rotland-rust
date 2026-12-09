pack/examples/list.rs

pack/src/lib.rs
pub mod marker
pub mod model
pub mod skeleton
pub mod vertex

pack/src/marker.rs
pub struct Marker { name: String, translation: [f32; 3], rotation: [f32; 4], scale: [f32; 3] } // Named empty node exported from Blender (e.g. `loot_1`, `spawn_1`, `grip_L`, `door_1`).
pub struct ConvexCollider { name: String, points: Vec<[f32; 3]> } // A convex collision volume extracted from a `-convcolonly` or `-col` mesh node.

pack/src/model.rs
pub const PACK_VERSION: u32 // Pack version for compatibility checking.
pub struct Model { name: String, folder: String, vertices: Vec<PackVertex>, bounds_min: [f32; 3], bounds_max: [f32; 3], markers: Vec<Marker>, colliders: Vec<ConvexCollider>, skeleton: Option<Skeleton>, clips: Vec<Clip> } // A single baked 3D asset ready for GPU upload and game logic.
pub struct ModelPack { version: u32, models: Vec<Model> } // The entire collection of baked game models in one compact binary file.
ModelPack::new(models: Vec<Model>) -> Self // Create a new pack with the current format version.
ModelPack::load(path: impl AsRef<Path>) -> Result<Self, String> // Load and deserialize a binary model pack from disk.
ModelPack::save(&self, path: impl AsRef<Path>) -> Result<(), String> // Serialize and write the binary model pack to disk.
ModelPack::find(&self, name: &str) -> Option<&Model> // Look up a model by its name (without folder or extension).

pack/src/skeleton.rs
pub struct Skeleton { joints: Vec<Joint> } // Hierarchical bone skeleton for skinned models.
pub struct Joint { name: String, parent: Option<u16>, inverse_bind: [f32; 16], rest_translation: [f32; 3], rest_rotation: [f32; 4], rest_scale: [f32; 3] } // A single bone joint in a skeleton.
pub struct Clip { name: String, duration: f32, channels: Vec<Channel> } // Skeletal animation clip.
pub struct Channel { joint: u16, kind: ChannelKind, interpolation: Interpolation, times: Vec<f32>, values: Vec<[f32; 4]> } // A single animated property track targeting a joint.
pub enum ChannelKind { Translation, Rotation, Scale } // Target transformation type for an animation track.
pub enum Interpolation { Step, Linear } // Interpolation curve between animation keyframes.

pack/src/vertex.rs
pub struct PackVertex { position: [f32; 3], normal: [f32; 3], color: [u8; 4], bone: u8, _pad: [u8; 3] } // Vertex layout shared by baker, asset pack and GPU renderer.
