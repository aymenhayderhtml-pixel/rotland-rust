//! The stadium on its reserved 2x2 group (R45-03): site, layout data and per-chunk placement.
//! Pure logic, no GPU.
//!
//! Stadium-local frame (`data/stadium.json`): `x` runs along the city site's +X, `z` along its
//! +Y (so north is -z), origin at the middle of the 2x2 group, in metres. Data yaw is relative
//! to the site yaw, the same as the army line.

use std::sync::OnceLock;

use glam::{Vec2, Vec3};
use serde::Deserialize;

use crate::metro::layout::{MetroBlock, MetroLayout, Reserved};
use crate::metro::loot_helpers::{in_chunk, make_spot};
use crate::metro::places::PlaceChunk;
use crate::metro::state::MetroWorld;
use crate::scatter::PropInstance;

/// Project path of the layout data.
pub const STADIUM_DATA: &str = "data/stadium.json";
/// Blocks per side of the stadium group. // data: metro.json reserved (stadium w 2, h 2)
const GROUP_BLOCKS: i32 = 2;
/// Gate points: north, east, south, west, in that order. // new: DECISIONS 2026-11-28
pub const GATE_COUNT: usize = 4;
/// Props are built at full size. // new: DECISIONS 2026-11-27
const SCALE_ONE: f32 = 1.0;

/// One placed model: stadium-local `x`/`z`, data `yaw` relative to the site, `len` (optional)
/// is the model's length along its own long axis.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StadiumEntry {
    pub model: String,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    #[serde(default)]
    pub len: f32,
}

/// One loot container of the relief camp.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StadiumCrate {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub model: String,
    pub table: String,
}

/// The whole stadium layout as data (`data/stadium.json`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StadiumLayout {
    /// Map label of the stadium ("Stadium").
    #[serde(default)]
    pub map_label: String,
    /// Half sizes of the outer oval (x, z).
    pub outer_half: [f32; 2],
    /// Half sizes of the pitch rectangle (x, z).
    pub pitch_half: [f32; 2],
    /// Clear apron (metres) round the outer oval, in front of the gates: no biome scatter there.
    #[serde(default)]
    pub apron_m: f32,
    #[serde(default)]
    pub stands: Vec<StadiumEntry>,
    #[serde(default)]
    pub floodlights: Vec<StadiumEntry>,
    /// Exactly `GATE_COUNT` points on the outer oval: north, east, south, west.
    #[serde(default)]
    pub gates: Vec<StadiumEntry>,
    pub pitch: StadiumEntry,
    #[serde(default)]
    pub goals: Vec<StadiumEntry>,
    #[serde(default)]
    pub relief_camp: Vec<StadiumEntry>,
    #[serde(default)]
    pub crates: Vec<StadiumCrate>,
}

impl StadiumLayout {
    /// Parses and checks a `stadium.json` string.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let layout: Self = serde_json::from_str(json).map_err(|e| format!("stadium.json: {e}"))?;
        layout.validate()?;
        Ok(layout)
    }

    fn validate(&self) -> Result<(), String> {
        if self.stands.is_empty() || self.gates.len() != GATE_COUNT || self.crates.is_empty() {
            return Err("stadium.json needs stands, exactly four gates and at least one crate".into());
        }
        if self.outer_half[0] <= self.pitch_half[0] || self.outer_half[1] <= self.pitch_half[1] {
            return Err("stadium.json: outerHalf must be bigger than pitchHalf".into());
        }
        if self.crates.iter().any(|c| c.table.is_empty()) {
            return Err("stadium.json: every crate needs a loot table".into());
        }
        Ok(())
    }
}

/// Cached layout loaded from `data/stadium.json`.
pub fn default_stadium() -> &'static StadiumLayout {
    static CACHE: OnceLock<StadiumLayout> = OnceLock::new();
    CACHE.get_or_init(|| {
        let path = paths::repo_path(STADIUM_DATA);
        let json = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        StadiumLayout::from_json(&json).expect("data/stadium.json must be valid")
    })
}

/// Where the stadium sits: `centre` is the group centre (world XZ), `yaw` the site yaw, `gates`
/// the four gate points (world XZ, north, east, south, west), and the two half sizes in
/// stadium-local metres.
#[derive(Debug, Clone, PartialEq)]
pub struct StadiumSite {
    pub centre: Vec2,
    pub yaw: f32,
    pub gates: [Vec2; 4],
    pub pitch_half: Vec2,
    pub outer_half: Vec2,
}

impl StadiumSite {
    /// Stadium-local `(x, z)` to world XZ.
    pub fn to_world(&self, x: f32, z: f32) -> Vec2 {
        self.centre + rotate(Vec2::new(x, z), self.yaw)
    }

    /// World XZ to stadium-local `(x, z)`.
    pub fn to_local(&self, p: Vec2) -> Vec2 {
        rotate(p - self.centre, -self.yaw)
    }
}

/// Rotates `v` by `yaw` with the same convention as `MetroSite::to_world`.
fn rotate(v: Vec2, yaw: f32) -> Vec2 {
    let (s, c) = yaw.sin_cos();
    Vec2::new(v.x * c + v.y * s, -v.x * s + v.y * c)
}

/// The stadium frame from the reserved 2x2 `Stadium` group. `None` when the group is not all
/// there (any of its four cells is missing or not reserved as a stadium).
pub fn stadium_site(layout: &MetroLayout) -> Option<StadiumSite> {
    let data = default_stadium();
    let (ix0, iz0) = layout
        .blocks
        .iter()
        .filter(|b| b.reserved == Some(Reserved::Stadium))
        .map(|b| (b.ix, b.iz))
        .reduce(|(ax, az), (bx, bz)| (ax.min(bx), az.min(bz)))?;
    let mut lo = Vec2::splat(f32::MAX);
    let mut hi = Vec2::splat(f32::MIN);
    for dz in 0..GROUP_BLOCKS {
        for dx in 0..GROUP_BLOCKS {
            let block = stadium_block(layout, ix0 + dx, iz0 + dz)?;
            lo = lo.min(block.rect.0);
            hi = hi.max(block.rect.1);
        }
    }
    let probe = StadiumSite {
        centre: layout.site.to_world((lo + hi) * 0.5),
        yaw: layout.site.yaw,
        gates: [Vec2::ZERO; GATE_COUNT],
        pitch_half: Vec2::from(data.pitch_half),
        outer_half: Vec2::from(data.outer_half),
    };
    let gates = [0, 1, 2, 3].map(|i| probe.to_world(data.gates[i].x, data.gates[i].z));
    Some(StadiumSite { gates, ..probe })
}

fn stadium_block(layout: &MetroLayout, ix: i32, iz: i32) -> Option<&MetroBlock> {
    layout.block_at(ix, iz).filter(|b| b.reserved == Some(Reserved::Stadium))
}

/// True when `p` lies inside the outer oval (the stadium's walls).
pub fn stadium_contains(site: &StadiumSite, p: Vec2) -> bool {
    let l = site.to_local(p);
    (l.x / site.outer_half.x).powi(2) + (l.y / site.outer_half.y).powi(2) <= 1.0
}

/// True when `p` lies inside the outer oval grown by `apron_m` (the stadium and its plaza). Biome
/// scatter (trees, bushes, tufts) keeps out of this area.
pub fn stadium_clear_contains(site: &StadiumSite, apron_m: f32, p: Vec2) -> bool {
    let l = site.to_local(p);
    let h = site.outer_half + Vec2::splat(apron_m);
    (l.x / h.x).powi(2) + (l.y / h.y).powi(2) <= 1.0
}

/// The stadium frame cached per city layout (the group scan is too slow to repeat per prop).
fn stadium_site_cached(layout: &MetroLayout) -> Option<StadiumSite> {
    type Memo = Option<((Vec2, f32), Option<StadiumSite>)>;
    thread_local! {
        static MEMO: std::cell::RefCell<Memo> = const { std::cell::RefCell::new(None) };
    }
    let key = (layout.site.center, layout.site.yaw);
    MEMO.with(|memo| {
        let mut memo = memo.borrow_mut();
        if let Some((k, site)) = memo.as_ref()
            && *k == key
        {
            return site.clone();
        }
        let site = stadium_site(layout);
        *memo = Some((key, site.clone()));
        site
    })
}

/// True when world point `p` is in the stadium's clear area (outer oval plus apron). False when
/// the city has no stadium group.
pub fn in_stadium_clear(layout: &MetroLayout, p: Vec2) -> bool {
    stadium_site_cached(layout).is_some_and(|site| stadium_clear_contains(&site, default_stadium().apron_m, p))
}

/// Every stadium prop and crate whose centre falls in `chunk`, at `height(x, z)`.
/// Stands, floodlights, gates, pitch, goals and relief camp are props; crates use their loot table.
pub fn stadium_in_chunk(
    metro: &MetroWorld,
    chunk: (i32, i32),
    height: &dyn Fn(f32, f32) -> f32,
) -> PlaceChunk {
    let Some(site) = stadium_site(&metro.layout) else {
        return PlaceChunk::default();
    };
    let data = default_stadium();
    let mut out = PlaceChunk::default();

    let entries = data
        .stands
        .iter()
        .chain(&data.floodlights)
        .chain(&data.gates)
        .chain(std::iter::once(&data.pitch))
        .chain(&data.goals)
        .chain(&data.relief_camp);
    for e in entries {
        let w = site.to_world(e.x, e.z);
        if !in_chunk(w.x, w.y, chunk) {
            continue;
        }
        let pos = Vec3::new(w.x, height(w.x, w.y), w.y);
        out.props.push(PropInstance::new(e.model.as_str(), pos, site.yaw + e.yaw, SCALE_ONE));
    }

    for c in &data.crates {
        let w = site.to_world(c.x, c.z);
        if !in_chunk(w.x, w.y, chunk) {
            continue;
        }
        let pos = Vec3::new(w.x, height(w.x, w.y), w.y);
        out.crates.push(make_spot("stadium", pos, site.yaw + c.yaw, &c.table, Some(&c.model)));
    }
    out
}
