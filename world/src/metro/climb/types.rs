use super::*;

/// District / role of a climbable tower.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClimbKind {
    Midtown,
    Core,
    Landmark,
}

/// Interior theme of a stop-off floor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopKind {
    Office,
    Flat,
    Camp,
}

impl StopKind {
    pub fn key(self) -> &'static str {
        match self {
            StopKind::Office => "office",
            StopKind::Flat => "flat",
            StopKind::Camp => "camp",
        }
    }
}

/// One climbable tower in the city: its index, kind, stop-off floors and local deck height.
#[derive(Debug, Clone, PartialEq)]
pub struct ClimbTower {
    pub tower: usize,
    pub kind: ClimbKind,
    pub stop_floors: Vec<u32>,
    pub stop_kinds: Vec<StopKind>,
    pub deck_y: f32,
}

/// One vertical ladder rail emitted by a climbable tower or rooftop link.
#[derive(Debug, Clone, PartialEq)]
pub struct ClimbLadder {
    pub foot: Vec3,
    pub deck: Vec3,
    pub id: String,
}

/// Extra world-space box collider (e.g. the landmark mast platform and rails).
#[derive(Debug, Clone, PartialEq)]
pub struct ClimbBox {
    pub centre: Vec3,
    pub yaw: f32,
    pub half: Vec3,
}

/// Chunk contents emitted by climbable towers, rooftops or fire escapes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClimbChunk {
    pub pois: Vec<PoiInstance>,
    pub props: Vec<PropInstance>,
    pub crates: Vec<LootSpot>,
    pub ladders: Vec<ClimbLadder>,
    pub boxes: Vec<ClimbBox>,
}
