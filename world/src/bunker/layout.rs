//! The bunker's layout graph: spaces are rooms, corridors, stairwells and the hatch; links join
//! them. This is the part the generic inside mode sees (`InsideLayout`), plus the box arithmetic
//! the mesh and the spawn points use.

use glam::Vec3;
use serde::Deserialize;

use super::config::BunkerConfig;
use crate::inside_world::InsideLayout;

/// What a space is for (it picks the wall colour and whether stairs are built).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpaceKind {
    Room,
    Corridor,
    Stairs,
    Hatch,
}

/// One box space of the bunker, in bunker-local metres.
#[derive(Debug, Clone, PartialEq)]
pub struct Space {
    pub id: String,
    pub kind: SpaceKind,
    pub min: Vec3,
    pub max: Vec3,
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

/// The whole bunker layout: its spaces, its links and the adjacency lists.
#[derive(Debug, Clone, Default)]
pub struct BunkerLayout {
    spaces: Vec<Space>,
    links: Vec<Link>,
    /// For every space: the spaces joined to it (link order).
    adjacent: Vec<Vec<usize>>,
}

impl BunkerLayout {
    /// Builds the layout from the data (the config was validated first).
    pub fn new(cfg: &BunkerConfig) -> Self {
        let spaces: Vec<Space> = cfg
            .spaces
            .iter()
            .map(|s| Space {
                id: s.id.clone(),
                kind: s.kind,
                min: s.min_vec(),
                max: s.max_vec(),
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
        Self { spaces, links, adjacent }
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

    /// Bounds (min, max) of the whole bunker.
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

impl InsideLayout for BunkerLayout {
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
