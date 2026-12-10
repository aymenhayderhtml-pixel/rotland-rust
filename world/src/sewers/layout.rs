//! The sewers' layout graph: spaces are tunnels, junction rooms, the pump room, the ladder shaft
//! and the manhole; links join them. This is the part the generic inside mode sees
//! (`InsideLayout`), plus the water query the player slowdown uses.

use glam::Vec3;
use serde::Deserialize;

use super::config::SewersConfig;
use crate::inside_world::InsideLayout;

/// What a space is for (it picks the brick colour and what the mesh adds).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpaceKind {
    Tunnel,
    Junction,
    Pump,
    Ladder,
    Manhole,
}

/// One box space of the sewers, in sewers-local metres.
#[derive(Debug, Clone, PartialEq)]
pub struct Space {
    pub id: String,
    pub kind: SpaceKind,
    pub min: Vec3,
    pub max: Vec3,
    /// True: the space holds the water channel.
    pub water: bool,
}

impl Space {
    pub fn centre(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn size(&self) -> Vec3 {
        self.max - self.min
    }

    pub fn floor_y(&self) -> f32 {
        self.min.y
    }

    /// The long horizontal axis: 0 = x, 1 = z (the water channel and pipes run along it).
    pub fn long_axis(&self) -> usize {
        if self.size().x >= self.size().z { 0 } else { 1 }
    }

    /// True when the point is inside the box (faces count as inside).
    pub fn contains(&self, p: Vec3) -> bool {
        p.cmpge(self.min).all() && p.cmple(self.max).all()
    }

    /// Distance from the point to the box (0 inside).
    pub fn distance(&self, p: Vec3) -> f32 {
        (p - p.clamp(self.min, self.max)).length()
    }
}

/// Two spaces joined by a doorway.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub a: usize,
    pub b: usize,
}

/// The whole sewers layout: its spaces, its links and the adjacency lists.
#[derive(Debug, Clone, Default)]
pub struct SewerLayout {
    spaces: Vec<Space>,
    links: Vec<Link>,
    /// For every space: the spaces joined to it (link order).
    adjacent: Vec<Vec<usize>>,
    /// The water surface in sewers-local metres.
    water_level: f32,
}

impl SewerLayout {
    /// Builds the layout from the data (the config was validated first).
    pub fn new(cfg: &SewersConfig) -> Self {
        let spaces: Vec<Space> = cfg
            .spaces
            .iter()
            .map(|s| Space {
                id: s.id.clone(),
                kind: s.kind,
                min: s.min_vec(),
                max: s.max_vec(),
                water: s.water,
            })
            .collect();
        let index = |id: &str| spaces.iter().position(|s| s.id == id);
        let links: Vec<Link> = cfg
            .links
            .iter()
            .filter_map(|l| Some(Link { a: index(&l.from)?, b: index(&l.to)? }))
            .collect();
        let mut adjacent = vec![Vec::new(); spaces.len()];
        for l in &links {
            adjacent[l.a].push(l.b);
            adjacent[l.b].push(l.a);
        }
        Self { spaces, links, adjacent, water_level: cfg.water_level_m }
    }

    pub fn spaces(&self) -> &[Space] {
        &self.spaces
    }

    pub fn links(&self) -> &[Link] {
        &self.links
    }

    pub fn neighbours(&self, part: usize) -> &[usize] {
        self.adjacent.get(part).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// The space with this id.
    pub fn space_index(&self, id: &str) -> Option<usize> {
        self.spaces.iter().position(|s| s.id == id)
    }

    /// The first space holding the point, if any.
    pub fn part_at(&self, p: Vec3) -> Option<usize> {
        self.spaces.iter().position(|s| s.contains(p))
    }

    /// Distance from the point to the nearest space (0 inside one).
    pub fn distance(&self, p: Vec3) -> f32 {
        self.spaces.iter().map(|s| s.distance(p)).fold(f32::MAX, f32::min)
    }

    /// The water surface height.
    pub fn water_level(&self) -> f32 {
        self.water_level
    }

    /// How deep the point is in the water channel (None when it is dry: on a walkway, in a junction
    /// room or above the surface).
    pub fn water_at(&self, p: Vec3) -> Option<f32> {
        if !self.spaces.iter().any(|s| s.water && s.contains(p)) {
            return None;
        }
        let depth = self.water_level - p.y;
        (depth > 0.0).then_some(depth)
    }

    /// The spaces holding the water channel, in data order.
    pub fn water_spaces(&self) -> Vec<usize> {
        (0..self.spaces.len()).filter(|&i| self.spaces[i].water).collect()
    }

    /// Graph steps from one space to every space (`usize::MAX` when unreachable).
    pub fn hops_from(&self, part: usize) -> Vec<usize> {
        let mut hops = vec![usize::MAX; self.spaces.len()];
        if part >= hops.len() {
            return hops;
        }
        hops[part] = 0;
        let mut queue = std::collections::VecDeque::from([part]);
        while let Some(p) = queue.pop_front() {
            for &q in &self.adjacent[p] {
                if hops[q] == usize::MAX {
                    hops[q] = hops[p] + 1;
                    queue.push_back(q);
                }
            }
        }
        hops
    }

    /// Bounds (min, max) of the whole sewers.
    pub fn all_bounds(&self) -> (Vec3, Vec3) {
        self.spaces.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), s| (lo.min(s.min), hi.max(s.max)),
        )
    }

    /// The spaces of one kind, in data order.
    pub fn of_kind(&self, kind: SpaceKind) -> Vec<usize> {
        (0..self.spaces.len()).filter(|&i| self.spaces[i].kind == kind).collect()
    }
}

impl InsideLayout for SewerLayout {
    fn part_at(&self, local: Vec3) -> Option<usize> {
        self.part_at(local)
    }

    fn part_index(&self, name: &str) -> Option<usize> {
        self.space_index(name)
    }

    fn part_name(&self, part: usize) -> String {
        self.spaces.get(part).map(|s| s.id.clone()).unwrap_or_default()
    }

    fn hops_from(&self, part: usize) -> Vec<usize> {
        self.hops_from(part)
    }
}
