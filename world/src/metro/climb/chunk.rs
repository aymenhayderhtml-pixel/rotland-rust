use super::*;

/// Emits stairwell modules, floor numbers, lobby sign, stop-floor POIs, hatch and mast for `chunk`.
pub fn climb_in_chunk(
    metro: &MetroWorld,
    chunk: (i32, i32),
    height: &dyn Fn(f32, f32) -> f32,
) -> ClimbChunk {
    climb_in_chunk_with(metro, chunk, height, &|_| &[])
}

/// Same as `climb_in_chunk`, with an explicit lookup for stop-floor interior crates (R43-04).
pub fn climb_in_chunk_with<'a>(
    metro: &MetroWorld,
    chunk: (i32, i32),
    height: &dyn Fn(f32, f32) -> f32,
    floor_crates: &dyn Fn(&str) -> &'a [FloorCrateEntry],
) -> ClimbChunk {
    let mut out = ClimbChunk::default();
    let cfg = &metro.config.climb;
    let styles = default_styles();
    for plan in climb_towers(metro) {
        let t = &metro.towers[plan.tower];
        if !in_chunk(t.pos.x, t.pos.y, chunk) {
            continue;
        }
        let style = style_for(styles, t.style).unwrap_or(&styles[0]);
        let fh = if style.floor_height > 0.0 { style.floor_height } else { DEFAULT_FLOOR_HEIGHT };
        let gy = height(t.pos.x, t.pos.y);
        let shaft_z = cfg.shaft_centre_z_share * t.size as f32;

        out.props.push(PropInstance::new("tw_stair_open", local_to_world(t, 0.0, 0.0, shaft_z, gy), t.yaw, 1.0));
        out.props.push(PropInstance::new("tw_stair_flight", local_to_world(t, 0.0, fh, shaft_z, gy), t.yaw, 1.0));
        // Lobby "ROOF" sign on the front exterior wall beside the 2.8 m door gap.
        out.props.push(PropInstance::new("stair_sign_roof", local_to_world(t, 2.0, 2.0, -t.half.y - 0.05, gy), t.yaw, 1.0)); // new: DECISIONS 2026-11-27

        let mut rng = DotnetRandom::new(mix_seed(&metro.layout.site, plan.tower as u64, b"stair"));
        for i in 0..t.floors {
            let fy = style.base_height + i as f32 * fh;
            let pos = local_to_world(t, 0.0, fy, shaft_z, gy);
            if i + 1 == t.floors {
                out.props.push(PropInstance::new("tw_stair_top", pos, t.yaw, 1.0));
            } else if plan.stop_floors.contains(&i) {
                out.props.push(PropInstance::new("tw_stair_open", pos, t.yaw, 1.0));
            } else if rng.next_double() < f64::from(cfg.stair_zombie_chance) {
                out.pois.push(PoiInstance::new(format!("metro_stair_{}_{i}", plan.tower), "tw_stair_flight_z", pos, t.yaw));
            } else {
                let model = if rng.next_double() < f64::from(cfg.stair_b_chance) { "tw_stair_flight_b" } else { "tw_stair_flight" };
                out.props.push(PropInstance::new(model, pos, t.yaw, 1.0));
            }
            push_floor_digits(&mut out.props, t, i + 2, fy, shaft_z, gy);
        }

        for (&fi, &sk) in plan.stop_floors.iter().zip(&plan.stop_kinds) {
            let fy = style.base_height + fi as f32 * fh;
            let sz = module_size_at(t, fi, style, &metro.config.towers.setbacks);
            let model = format!("tw_interior_{}_{sz}", sk.key());
            let poi = PoiInstance::new(format!("metro_floor_{}_{fi}", plan.tower), &model, local_to_world(t, 0.0, fy, 0.0, gy), t.yaw)
                .with_loot_table(format!("metro_tower_{}", sk.key()));
            out.pois.push(poi);
            for (n, c) in floor_crates(&model).iter().enumerate() {
                let mut spot = LootSpot::new(format!("metro_floor_{}_{fi}_c{n}", plan.tower), local_to_world(t, c.x, fy + c.y, c.z, gy), t.yaw + c.yaw, BiomeId::Plains);
                spot.table = Some(c.table.clone().unwrap_or_else(|| format!("metro_tower_{}", sk.key())));
                spot.model = Some(c.model.clone());
                out.crates.push(spot);
            }
        }

        let top_y = style.base_height + t.floors.saturating_sub(1) as f32 * fh;
        let (hx, hz) = (cfg.hatch[0], shaft_z + cfg.hatch[1]);
        out.ladders.push(ClimbLadder {
            foot: local_to_world(t, hx, top_y, hz, gy),
            deck: local_to_world(t, hx + HATCH_CLEAR_STEP_M, plan.deck_y, hz, gy),
            id: format!("metro_hatch_{}", plan.tower),
        });
        push_ladder_segs(&mut out.props, t, hx, hz, top_y, plan.deck_y, gy);
        out.props.push(PropInstance::new("roof_hatch", local_to_world(t, hx, plan.deck_y, hz, gy), t.yaw, 1.0));

        if plan.kind == ClimbKind::Landmark {
            push_mast(&mut out, t, style, plan.tower, plan.deck_y, gy, cfg);
        }
    }
    out
}

pub(super) fn push_floor_digits(props: &mut Vec<PropInstance>, t: &TowerSpot, num: u32, fy: f32, shaft_z: f32, gy: f32) {
    let (ly, lz) = (fy + 1.6, shaft_z - 2.98); // new: DECISIONS 2026-11-27 (inside landing -Z wall)
    if num >= 10 {
        props.push(PropInstance::new(format!("stair_digit_{}", (num / 10) % 10), local_to_world(t, 1.0, ly, lz, gy), t.yaw, 1.0));
        props.push(PropInstance::new(format!("stair_digit_{}", num % 10), local_to_world(t, 1.25, ly, lz, gy), t.yaw, 1.0)); // new: DECISIONS 2026-11-27 (digit spacing)
    } else {
        props.push(PropInstance::new(format!("stair_digit_{num}"), local_to_world(t, 1.0, ly, lz, gy), t.yaw, 1.0));
    }
}

pub(super) fn push_ladder_segs(props: &mut Vec<PropInstance>, t: &TowerSpot, lx: f32, lz: f32, y0: f32, y1: f32, gy: f32) {
    let mut y = y0;
    while y < y1 {
        props.push(PropInstance::new("roof_ladder_seg", local_to_world(t, lx, y, lz, gy), t.yaw, 1.0));
        y += 1.0;
    }
}

pub(super) fn push_mast(out: &mut ClimbChunk, t: &TowerSpot, style: &StyleDef, tower: usize, deck_y: f32, gy: f32, cfg: &ClimbConfig) {
    let fh = if style.floor_height > 0.0 { style.floor_height } else { DEFAULT_FLOOR_HEIGHT };
    let crown_y = style.base_height + t.floors as f32 * fh;
    let plat_top = crown_y + cfg.mast.platform_y + MAST_PLATFORM_SLAB_T;
    let [fx, fz] = cfg.mast.ladder_foot;
    let [tx, tz] = cfg.mast.ladder_top;
    out.ladders.push(ClimbLadder {
        foot: local_to_world(t, fx, deck_y, fz, gy),
        deck: local_to_world(t, tx, plat_top, tz, gy),
        id: format!("metro_mast_{tower}"),
    });
    push_ladder_segs(&mut out.props, t, fx, fz, deck_y, plat_top, gy);

    let ph = cfg.mast.platform_half;
    let slab_y = crown_y + cfg.mast.platform_y + MAST_PLATFORM_SLAB_T * 0.5;
    out.boxes.push(ClimbBox { centre: local_to_world(t, 0.0, slab_y, 0.0, gy), yaw: t.yaw, half: Vec3::new(ph, MAST_PLATFORM_SLAB_T * 0.5, ph) });
    let rail_y = (plat_top + crown_y + cfg.mast.platform_y + MAST_RAIL_TOP) * 0.5;
    let rail_hy = (crown_y + cfg.mast.platform_y + MAST_RAIL_TOP - plat_top) * 0.5;
    let r_pos = ph - 0.1; // new: DECISIONS 2026-11-27 (landmarks.py rails at +-2.9)
    for (cx, cz, hx, hz) in [
        (0.0, -r_pos, ph, MAST_RAIL_HALF_T),
        (-r_pos, 0.0, MAST_RAIL_HALF_T, ph),
        (r_pos, 0.0, MAST_RAIL_HALF_T, ph),
        (-1.8, r_pos, 1.2, MAST_RAIL_HALF_T), // new: DECISIONS 2026-11-27 (+Z rail split for ladder gap)
        (1.8, r_pos, 1.2, MAST_RAIL_HALF_T),  // new: DECISIONS 2026-11-27
    ] {
        out.boxes.push(ClimbBox { centre: local_to_world(t, cx, rail_y, cz, gy), yaw: t.yaw, half: Vec3::new(hx, rail_hy, hz) });
    }

    out.props.push(PropInstance::new("radio_console", local_to_world(t, -0.2, plat_top, -2.1, gy), t.yaw, 1.0)); // new: DECISIONS 2026-11-27
    let mut crate_spot = LootSpot::new("metro_radio_crate", local_to_world(t, -2.1, plat_top, -2.1, gy), t.yaw, BiomeId::Plains);
    crate_spot.model = Some("army_crate".to_string());
    crate_spot.table = Some("metro_radio".to_string());
    out.crates.push(crate_spot);
}

pub(crate) fn module_size_at(t: &TowerSpot, floor: u32, style: &StyleDef, setbacks: &[SetbackSpec]) -> u32 {
    if !t.landmark {
        return t.size;
    }
    let mut active: Option<(u32, u32)> = None;
    for sb in setbacks {
        let sb_floor = (t.floors as f32 * sb.at_floor).round() as u32;
        if floor >= sb_floor && active.is_none_or(|(f, _)| sb_floor >= f) {
            let target = t.size as f32 * sb.footprint_share;
            let sz = style.sizes.iter().copied().filter(|&s| (s as f32) <= target).max()
                .unwrap_or_else(|| *style.sizes.iter().min().unwrap_or(&24)); // data: metro.json minSize
            active = Some((sb_floor, sz));
        }
    }
    active.map_or(t.size, |(_, sz)| sz)
}

pub(super) fn local_to_world(t: &TowerSpot, lx: f32, ly: f32, lz: f32, ground_y: f32) -> Vec3 {
    let (sin_y, cos_y) = t.yaw.sin_cos();
    Vec3::new(t.pos.x + lx * cos_y + lz * sin_y, ground_y + ly, t.pos.y - lx * sin_y + lz * cos_y)
}

pub(super) fn mix_seed(site: &MetroSite, index: u64, salt: &[u8]) -> i32 {
    let mut hash = FNV_OFFSET;
    let mut feed = |bytes: &[u8]| {
        for &b in bytes {
            hash ^= u32::from(b);
            hash = hash.wrapping_mul(FNV_PRIME);
        }
    };
    feed(site.key.as_bytes());
    feed(&site.center.x.to_bits().to_le_bytes());
    feed(&site.center.y.to_bits().to_le_bytes());
    feed(&index.to_le_bytes());
    feed(salt);
    hash as i32
}
