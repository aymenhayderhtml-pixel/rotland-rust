//! Graph helpers for the mine layout. Parts are numbered: nodes first (0..nodes.len()),
//! then tunnels (nodes.len()..). Pure data, no geometry.

use glam::Vec3;

use super::config::MineConfig;

fn vec(p: [f32; 3]) -> Vec3 {
    Vec3::new(p[0], p[1], p[2])
}

/// Index of the node with this id.
pub fn node_index(cfg: &MineConfig, id: &str) -> Option<usize> {
    cfg.nodes.iter().position(|n| n.id == id)
}

/// Number of parts (nodes + tunnels).
pub fn part_count(cfg: &MineConfig) -> usize {
    cfg.nodes.len() + cfg.tunnels.len()
}

/// The two node indices a tunnel joins.
pub fn tunnel_nodes(cfg: &MineConfig, tunnel: usize) -> (usize, usize) {
    let t = &cfg.tunnels[tunnel];
    let find = |id: &str| node_index(cfg, id).unwrap_or(0);
    (find(&t.from), find(&t.to))
}

/// Start and end point of a tunnel (its node centres).
pub fn tunnel_ends(cfg: &MineConfig, tunnel: usize) -> (Vec3, Vec3) {
    let (a, b) = tunnel_nodes(cfg, tunnel);
    (vec(cfg.nodes[a].pos), vec(cfg.nodes[b].pos))
}

/// Length of one tunnel in metres.
pub fn tunnel_length(cfg: &MineConfig, tunnel: usize) -> f32 {
    let (a, b) = tunnel_ends(cfg, tunnel);
    a.distance(b)
}

/// Axis-aligned bounds (min, max) of one part, in metres.
pub fn part_bounds(cfg: &MineConfig, part: usize) -> (Vec3, Vec3) {
    let n = cfg.nodes.len();
    if part < n {
        let node = &cfg.nodes[part];
        let c = vec(node.pos);
        let s = vec(node.size);
        return (c - s, c + s);
    }
    let t = &cfg.tunnels[part - n];
    let (a, b) = tunnel_ends(cfg, part - n);
    let r = Vec3::splat(t.width.max(t.height) * 0.5);
    (a.min(b) - r, a.max(b) + r)
}

/// Bounds (min, max) of the whole mine.
pub fn all_bounds(cfg: &MineConfig) -> (Vec3, Vec3) {
    (0..part_count(cfg))
        .map(|p| part_bounds(cfg, p))
        .fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), (a, b)| {
            (lo.min(a), hi.max(b))
        })
}

/// Parts whose bounds overlap the box (min, max) grown by `margin` metres.
pub fn parts_touching(cfg: &MineConfig, min: Vec3, max: Vec3, margin: f32) -> Vec<usize> {
    let (lo, hi) = (min - Vec3::splat(margin), max + Vec3::splat(margin));
    (0..part_count(cfg))
        .filter(|&p| {
            let (a, b) = part_bounds(cfg, p);
            a.cmple(hi).all() && b.cmpge(lo).all()
        })
        .collect()
}

/// Parts joined to this part: a node's tunnels, or a tunnel's two nodes.
pub fn neighbours(cfg: &MineConfig, part: usize) -> Vec<usize> {
    let n = cfg.nodes.len();
    if part < n {
        return (0..cfg.tunnels.len())
            .filter(|&t| {
                let (a, b) = tunnel_nodes(cfg, t);
                a == part || b == part
            })
            .map(|t| n + t)
            .collect();
    }
    let (a, b) = tunnel_nodes(cfg, part - n);
    vec![a, b]
}

/// Per part: can it be reached from the node `start` by walking through parts?
pub fn reachable_from(cfg: &MineConfig, start: &str) -> Vec<bool> {
    let mut seen = vec![false; part_count(cfg)];
    let Some(first) = node_index(cfg, start) else {
        return seen;
    };
    seen[first] = true;
    let mut stack = vec![first];
    while let Some(p) = stack.pop() {
        for q in neighbours(cfg, p) {
            if !seen[q] {
                seen[q] = true;
                stack.push(q);
            }
        }
    }
    seen
}

/// Total length of all tunnels in metres.
pub fn passage_length(cfg: &MineConfig) -> f32 {
    (0..cfg.tunnels.len()).map(|t| tunnel_length(cfg, t)).sum()
}
