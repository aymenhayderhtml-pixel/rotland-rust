//! The claim list: up to `maxClaims` claimed buildings, each with its flag spot and boards.

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// Save id of the claim list (`systems.extra["claims"]`).
pub const CLAIMS_SAVE_ID: &str = "claims";
/// Most claims a damaged save may keep (the shipped max is 3), so a broken file stays small.
pub const SAVE_MAX_CLAIMS: usize = 16;

/// One claimed building (a safehouse).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Claim {
    /// Stable id (the flag and the boarding job use it).
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// Boards on its windows and doors (0..=maxBoards).
    pub boards: u32,
    /// An outpost bed from a freed town (V10 N6): it never counts against `maxClaims`.
    #[serde(default)]
    pub outpost: bool,
}

impl Claim {
    /// A fresh claim at `at`.
    pub fn new(id: u32, at: Vec3) -> Self {
        Self { id, x: at.x, y: at.y, z: at.z, boards: 0, outpost: false }
    }

    /// Where the claim flag stands.
    pub fn position(&self) -> Vec3 {
        Vec3::new(self.x, self.y, self.z)
    }

    /// Ground distance from `at` to the claim flag.
    pub fn distance(&self, at: Vec3) -> f32 {
        Vec2::new(self.x - at.x, self.z - at.z).length()
    }
}

/// The saved safehouse claims.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Claims {
    next_id: u32,
    claims: Vec<Claim>,
}

impl Default for Claims {
    fn default() -> Self {
        Self::new()
    }
}

impl Claims {
    /// An empty claim list.
    pub fn new() -> Self {
        Self { next_id: 1, claims: Vec::new() }
    }

    pub fn list(&self) -> &[Claim] {
        &self.claims
    }

    pub fn len(&self) -> usize {
        self.claims.len()
    }

    pub fn is_empty(&self) -> bool {
        self.claims.is_empty()
    }

    /// True when no more claims fit.
    pub fn is_full(&self, max: usize) -> bool {
        self.claims.len() >= max
    }

    /// The claim flag nearest `at`, within `max_dist`.
    pub fn nearest(&self, at: Vec3, max_dist: f32) -> Option<&Claim> {
        self.claims
            .iter()
            .filter(|c| c.distance(at) <= max_dist)
            .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
    }

    /// The claim whose flag is within `radius` of `at`.
    pub fn at(&self, at: Vec3, radius: f32) -> Option<&Claim> {
        self.claims.iter().find(|c| c.distance(at) <= radius)
    }

    /// True when `at` lies inside any claim (the comfort and safehouse checks).
    pub fn inside_any(&self, at: Vec3, radius: f32) -> bool {
        self.at(at, radius).is_some()
    }

    pub fn get(&self, id: u32) -> Option<&Claim> {
        self.claims.iter().find(|c| c.id == id)
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut Claim> {
        self.claims.iter_mut().find(|c| c.id == id)
    }

    /// Adds a claim at `at` if there is room. Returns its id.
    pub fn add(&mut self, at: Vec3, max: usize) -> Option<u32> {
        if max == 0 || self.is_full(max) || !at.is_finite() {
            return None;
        }
        Some(self.push_claim(at, false))
    }

    /// Adds an outpost bed at `at` even when the claim cap is full (V10 N6). Returns its id.
    pub fn add_outpost(&mut self, at: Vec3) -> Option<u32> {
        if !at.is_finite() {
            return None;
        }
        Some(self.push_claim(at, true))
    }

    fn push_claim(&mut self, at: Vec3, outpost: bool) -> u32 {
        let id = self.next_id.max(1);
        self.next_id = id.saturating_add(1);
        let mut claim = Claim::new(id, at);
        claim.outpost = outpost;
        self.claims.push(claim);
        id
    }

    /// Removes the claim with `id`. True when one was removed.
    pub fn remove(&mut self, id: u32) -> bool {
        let before = self.claims.len();
        self.claims.retain(|c| c.id != id);
        self.claims.len() != before
    }

    /// Adds one board to a claim (capped at `max`). True when it was added.
    pub fn add_board(&mut self, id: u32, max: u32) -> bool {
        match self.get_mut(id) {
            Some(c) if c.boards < max => {
                c.boards += 1;
                true
            }
            _ => false,
        }
    }

    /// Takes one board off a claim. True when one was taken.
    pub fn remove_board(&mut self, id: u32) -> bool {
        match self.get_mut(id) {
            Some(c) if c.boards > 0 => {
                c.boards -= 1;
                true
            }
            _ => false,
        }
    }

    /// Drops broken entries and caps the list (a damaged save must not break the game).
    /// Outpost beds do not count against `max_claims` (V10 N6).
    pub(crate) fn sanitize(&mut self, max_claims: usize) {
        self.claims.retain(|c| c.x.is_finite() && c.y.is_finite() && c.z.is_finite());
        let mut regular = 0usize;
        let cap = max_claims.min(SAVE_MAX_CLAIMS);
        self.claims.retain(|c| {
            if c.outpost {
                true
            } else {
                regular += 1;
                regular <= cap
            }
        });
        self.claims.truncate(SAVE_MAX_CLAIMS);
        let mut seen = std::collections::HashSet::new();
        self.claims.retain(|c| c.id > 0 && seen.insert(c.id));
        let highest = self.claims.iter().map(|c| c.id).max().unwrap_or(0);
        self.next_id = self.next_id.max(highest.saturating_add(1)).max(1);
    }
}
