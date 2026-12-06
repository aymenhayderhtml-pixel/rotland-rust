use super::*;

/// Walkable roof deck height in world space (`ground_y` + local deck height).
pub fn roof_deck_y(t: &TowerSpot, style: &StyleDef, ground_y: f32) -> f32 {
    let fh = if style.floor_height > 0.0 { style.floor_height } else { DEFAULT_FLOOR_HEIGHT };
    let crown_y = ground_y + style.base_height + t.floors as f32 * fh;
    if t.landmark { crown_y + LANDMARK_MAST_DECK_HEIGHT } else { crown_y + style.roof_deck_height }
}

/// Picks the 5 climbable towers (2 Midtown, 2 Core + tallest landmark), memoised per layout.
pub fn climb_towers(metro: &MetroWorld) -> Vec<ClimbTower> {
    struct Memo {
        key: (Vec2, f32, f32, usize, usize, usize),
        towers: Rc<Vec<ClimbTower>>,
    }
    thread_local! {
        static MEMO: RefCell<Option<Memo>> = const { RefCell::new(None) };
    }
    let s = &metro.layout.site;
    let cfg = &metro.config.climb;
    let key = (s.center, s.yaw, s.half_size, metro.towers.len(), cfg.towers.midtown, cfg.towers.core);
    if let Some(hit) = MEMO.with(|m| m.borrow().as_ref().filter(|x| x.key == key).map(|x| Rc::clone(&x.towers))) {
        return (*hit).clone();
    }
    let computed = Rc::new(compute_climb_towers(metro));
    MEMO.with(|m| *m.borrow_mut() = Some(Memo { key, towers: Rc::clone(&computed) }));
    (*computed).clone()
}

pub(super) fn compute_climb_towers(metro: &MetroWorld) -> Vec<ClimbTower> {
    let cfg = &metro.config.climb;
    let styles = default_styles();
    let mut rng = DotnetRandom::new(mix_seed(&metro.layout.site, 0, b"climb"));
    let safe_block = metro.layout.blocks.iter().find(|b| b.reserved == Some(Reserved::SafeHouseTower)).map(|b| (b.ix, b.iz));

    let mut midtown_cands = Vec::new();
    let mut core_cands = Vec::new();
    for (i, t) in metro.towers.iter().enumerate() {
        if t.landmark || t.size < cfg.min_size || metro.damage.tower_is_replaced(i)
            || metro.damage.tower_is_burnt(t.block) || safe_block == Some(t.block)
        {
            continue;
        }
        let ave = faces_avenue(&metro.layout, t, metro.config.towers.lot_gap + metro.config.avenue_width * 0.5);
        match t.kind {
            TowerKind::Midrise => midtown_cands.push((i, ave)),
            TowerKind::Highrise => core_cands.push((i, ave)),
            _ => {}
        }
    }

    let mut picked_blocks: Vec<(i32, i32)> = Vec::new();
    let mut out = Vec::new();
    for (cands, want, kind, stop_count) in [
        (&mut midtown_cands, cfg.towers.midtown, ClimbKind::Midtown, cfg.stop_floors.midtown),
        (&mut core_cands, cfg.towers.core, ClimbKind::Core, cfg.stop_floors.core),
    ] {
        for idx in pick_district_towers(cands, &metro.towers, want, cfg.min_spacing_blocks, &mut picked_blocks, &mut rng) {
            out.push(build_climb_tower(idx, &metro.towers[idx], kind, stop_count, styles, metro, &mut rng));
        }
    }

    if let Some(tallest) = metro.towers.iter().enumerate()
        .filter(|(i, t)| t.landmark && !metro.damage.tower_is_replaced(*i))
        .max_by(|(_, a), (_, b)| a.height.total_cmp(&b.height))
        .map(|(i, _)| i)
    {
        out.push(build_climb_tower(
            tallest, &metro.towers[tallest], ClimbKind::Landmark, cfg.stop_floors.landmark, styles, metro, &mut rng,
        ));
    }
    out
}

pub(super) fn pick_district_towers(
    cands: &mut Vec<(usize, bool)>,
    towers: &[TowerSpot],
    want: usize,
    spacing: i32,
    picked_blocks: &mut Vec<(i32, i32)>,
    rng: &mut DotnetRandom,
) -> Vec<usize> {
    let mut chosen = Vec::new();
    for prefer_ave in [true, false] {
        while chosen.len() < want {
            let pool: Vec<usize> = cands.iter().enumerate()
                .filter(|(_, (idx, ave))| (!prefer_ave || *ave) && far_enough(towers[*idx].block, picked_blocks, spacing))
                .map(|(pos, _)| pos)
                .collect();
            if pool.is_empty() {
                break;
            }
            let pos = pool[rng.next(pool.len() as i32) as usize];
            let (idx, _) = cands.swap_remove(pos);
            picked_blocks.push(towers[idx].block);
            chosen.push(idx);
        }
    }
    chosen
}

pub(super) fn far_enough(block: (i32, i32), picked: &[(i32, i32)], spacing: i32) -> bool {
    picked.iter().all(|b| (block.0 - b.0).abs().max((block.1 - b.1).abs()) >= spacing)
}

pub(super) fn faces_avenue(layout: &MetroLayout, t: &TowerSpot, probe_dist: f32) -> bool {
    let front = Vec2::new(-t.yaw.sin(), -t.yaw.cos());
    layout.street_at(t.pos + front * (t.half.y + probe_dist)).is_some_and(|s| s.avenue)
}

pub(super) fn build_climb_tower(
    idx: usize,
    t: &TowerSpot,
    kind: ClimbKind,
    stop_count: usize,
    styles: &[StyleDef],
    metro: &MetroWorld,
    rng: &mut DotnetRandom,
) -> ClimbTower {
    let style = style_for(styles, t.style).unwrap_or(&styles[0]);
    let stop_floors = pick_stop_floors(t.floors, stop_count);
    let mut stop_kinds: Vec<StopKind> = (0..stop_floors.len())
        .map(|_| pick_weighted_stop(&metro.config.climb.stop_kinds, rng))
        .collect();
    if kind == ClimbKind::Landmark && let Some(last) = stop_kinds.last_mut() {
        *last = StopKind::Camp;
    }
    ClimbTower { tower: idx, kind, stop_floors, stop_kinds, deck_y: roof_deck_y(t, style, 0.0) }
}
