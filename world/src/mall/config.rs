//! Serde structs for `data/mall.json` (V10 W6 W4D). Every number of the Ruined Mall lives in that
//! file; this module only reads it and checks that the room graph names real rooms.

use std::collections::HashMap;

use serde::Deserialize;

/// The whole mall: room boxes, doors, escalators, colours, lamps, dressing and spawns.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MallConfig {
    pub id: String,
    /// Height of one storey (floor to floor), metres.
    pub floor_height_m: f32,
    /// Floor to ceiling inside a room, metres.
    pub room_height_m: f32,
    /// Floor and ceiling slab thickness, metres.
    pub slab_m: f32,
    /// Wall thickness, metres.
    pub wall_m: f32,
    pub door_width_m: f32,
    pub door_height_m: f32,
    /// The portal (street door) in mall-local metres.
    pub portal: [f32; 3],
    /// The room the player stands in for `--mall`.
    pub spot_room: String,
    /// The direction the player faces there (local x, z).
    pub spot_facing: [f32; 2],
    /// The room whose outer wall gets the street door.
    pub entrance: String,
    pub rooms: Vec<RoomDef>,
    pub doors: Vec<DoorDef>,
    /// Escalators joining a lower room and the room directly above it.
    pub escalators: Vec<StairDef>,
    /// The broken skylight over the atrium: its ceiling is cut open in the middle.
    pub skylight: SkylightDef,
    /// The upper atrium balcony ring with its railing (V10 QG).
    pub balcony: BalconyDef,
    /// Shop doorways are this wide (metres) instead of `door_width_m`.
    pub shop_door_width_m: f32,
    /// Shop kind -> front colour (wall beside the door and the sign strip above it), 0..=255.
    #[serde(default)]
    pub shop_fronts: HashMap<String, [u8; 3]>,
    pub colors: ColorsDef,
    pub lamps: LampDef,
    /// Wall and escalator building tolerances.
    pub mesh: MeshDef,
    /// Where furniture, containers and spawns sit in a room.
    pub prop_place: PropPlaceDef,
    /// Furniture per room kind.
    pub dress: Vec<RoomDress>,
    /// Loot containers per room kind (the model is drawn, the table is rolled on search).
    pub containers: Vec<ContainerRule>,
    pub zombies: ZombieDef,
    pub site: SiteDef,
}

/// One room: a box on one floor, `rect` = [minX, minZ, maxX, maxZ] in metres.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomDef {
    pub id: String,
    pub floor: i32,
    pub rect: [f32; 4],
    /// Room type: entrance, atrium, clothing, food_court, electronics, sports, pharmacy,
    /// escalator, collapsed.
    pub kind: String,
}

impl RoomDef {
    /// The open middle of this room: `hole` of its width and depth, centred. Returns
    /// [minX, minZ, maxX, maxZ].
    pub fn open_rect(&self, hole: f32) -> [f32; 4] {
        let [x0, z0, x1, z1] = self.rect;
        let (w, d) = (x1 - x0, z1 - z0);
        [
            x0 + w * (1.0 - hole) * 0.5,
            z0 + d * (1.0 - hole) * 0.5,
            x1 - w * (1.0 - hole) * 0.5,
            z1 - d * (1.0 - hole) * 0.5,
        ]
    }
}

/// The balcony ring: the upper atrium floor is open in the middle over the ground atrium.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BalconyDef {
    /// The top-floor atrium with the open middle and the railing.
    pub room: String,
    /// The ground atrium under the open middle (its ceiling is open too).
    pub open_room: String,
    /// Share of the room's width and depth left open (0..1).
    pub hole: f32,
    /// Railing height and thickness, metres.
    pub rail_m: f32,
    pub rail_thick_m: f32,
    /// Lamps hung under the open middle (the light shafts).
    pub shaft_lamps: usize,
}

/// A door between two rooms. `offset_m` shifts it from the middle of the shared wall.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DoorDef {
    pub a: String,
    pub b: String,
    #[serde(default)]
    pub offset_m: f32,
}

/// An escalator joining a lower room and the room directly above it.
#[derive(Debug, Clone, Deserialize)]
pub struct StairDef {
    pub lower: String,
    pub upper: String,
}

/// The broken skylight of the atrium: the ceiling slab is left out in the middle.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkylightDef {
    /// The top-floor room whose ceiling is open.
    pub room: String,
    /// Share of the room's width and depth left open (0..1).
    pub hole: f32,
}

/// Room colours, 0..=255 sRGB.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorsDef {
    pub wall: [u8; 3],
    pub floor: [u8; 3],
    pub ceiling: [u8; 3],
    pub stair: [u8; 3],
    pub shell: [u8; 3],
}

/// Lamp placement and look.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LampDef {
    /// One lamp every this many metres along a room's long axis.
    pub spacing_m: f32,
    /// Lamps hang this far under the ceiling.
    pub ceiling_m: f32,
    /// Share of lamps that flicker (0..1).
    pub flicker_share: f32,
    /// Flicker speed (radians per second).
    pub flicker_speed: f32,
}

/// Wall and escalator building tolerances (the `mesh` block).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeshDef {
    /// Smallest wall piece worth building, and the gap left at a doorway's ends.
    pub join_m: f32,
    /// Two rooms count as sharing a wall when their edges are this close.
    pub gap_m: f32,
    /// Escalator width is half the room's short side, kept between these two.
    pub stair_width_m: [f32; 2],
    /// The exterior shell stands this far outside the rooms (at least).
    pub shell_grow_m: f32,
}

/// Where furniture, containers and spawns sit in a room (the `propPlace` block).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PropPlaceDef {
    /// Side jitter of a furniture row, metres.
    pub jitter_m: f32,
    /// Furniture stays at least this far from a wall.
    pub min_inset_m: f32,
    /// Containers stand this far from a wall.
    pub container_inset_m: f32,
    /// Side jitter of a container row, metres.
    pub container_jitter_m: f32,
    /// Spawn points spread this far either side of a room's middle.
    pub spawn_side_m: f32,
    /// Placement fractions stay this far from a room's ends.
    pub edge_margin_m: f32,
}

/// Furniture of one room kind.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomDress {
    pub kind: String,
    pub props: Vec<PropRule>,
}

/// `count` pieces of `model`, kept `inset_m` from the walls.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PropRule {
    pub model: String,
    pub count: usize,
    #[serde(default)]
    pub inset_m: f32,
}

/// `count` loot containers of `model` in rooms of `kind`, rolling `table`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerRule {
    pub kind: String,
    pub model: String,
    pub count: usize,
    pub table: String,
}

/// Zombies inside the mall.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZombieDef {
    /// Zombie kind id from data/zombies.json.
    pub kind: String,
    pub max_awake: u32,
    pub respawn_days: u32,
    /// Minimum metres between two spawn points.
    pub spacing_m: f32,
    /// Spawn points stay this far from the room walls.
    pub inset_m: f32,
    /// No spawn point is closer than this to the player start spot.
    pub start_clear_m: f32,
    /// Spawn points per room kind.
    pub per_kind: std::collections::BTreeMap<String, u32>,
}

/// Where the mall stands (in the city, or near a town when the world has no city).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteDef {
    /// Gap between the town's radius and the mall's near wall.
    pub town_clearance_m: f32,
    /// Extra metres away from the town centre before the building starts.
    pub town_setback_m: f32,
    /// In the city, the mall uses the street nearest the centre within this distance (metres).
    pub city_max_dist_m: f32,
}

impl MallConfig {
    /// Parses the config from JSON text and checks the room graph.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| format!("mall.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads `data/mall.json` from the repo.
    pub fn load() -> Result<Self, String> {
        let path =
            paths::try_repo_path("data/mall.json").map_err(|e| format!("data/mall.json: {e}"))?;
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// The room with this id.
    pub fn room(&self, id: &str) -> Option<&RoomDef> {
        self.rooms.iter().find(|r| r.id == id)
    }

    fn validate(&self) -> Result<(), String> {
        if self.rooms.is_empty() {
            return Err("no rooms".into());
        }
        if self.floor_height_m <= self.room_height_m {
            return Err("floorHeightM must be larger than roomHeightM".into());
        }
        for (i, r) in self.rooms.iter().enumerate() {
            if r.id.is_empty() {
                return Err(format!("room {i} has no id"));
            }
            if self.rooms[..i].iter().any(|o| o.id == r.id) {
                return Err(format!("room '{}' appears twice", r.id));
            }
            if r.floor < 0 {
                return Err(format!("room '{}': floor must not be negative", r.id));
            }
            if r.rect[2] <= r.rect[0] || r.rect[3] <= r.rect[1] {
                return Err(format!("room '{}': rect must be positive", r.id));
            }
        }
        for d in &self.doors {
            for id in [&d.a, &d.b] {
                if self.room(id).is_none() {
                    return Err(format!("door names unknown room {id}"));
                }
            }
            if d.a == d.b {
                return Err(format!("door from '{}' to itself", d.a));
            }
        }
        for s in &self.escalators {
            for id in [&s.lower, &s.upper] {
                if self.room(id).is_none() {
                    return Err(format!("escalator names unknown room {id}"));
                }
            }
        }
        if self.room(&self.entrance).is_none() {
            return Err(format!("entrance room '{}' does not exist", self.entrance));
        }
        if self.room(&self.spot_room).is_none() {
            return Err(format!("spotRoom '{}' does not exist", self.spot_room));
        }
        if self.room(&self.skylight.room).is_none() {
            return Err(format!("skylight room '{}' does not exist", self.skylight.room));
        }
        if !(0.0..1.0).contains(&self.skylight.hole) {
            return Err("skylight hole must be between 0 and 1".into());
        }
        if self.site.city_max_dist_m <= 0.0 {
            return Err("site: cityMaxDistM must be positive".into());
        }
        Ok(())
    }
}
