use glam::{IVec2, Vec2};
use paths::repo_path;
use world::{LootPlacer, LootSpot, WorldGenerator};

const SEED: i32 = 42;

fn gen_world() -> WorldGenerator {
    WorldGenerator::from_data_dir(SEED, repo_path("data")).expect("world from data")
}

/// Chunks that cover the lake's water bounds (seed 42 lake).
fn lake_chunks(wgen: &WorldGenerator) -> Vec<IVec2> {
    let lake = wgen.lake().expect("lake present");
    let (min, max) = lake.water_bounds();
    let cs = WorldGenerator::CHUNK_SIZE;
    let mut out = Vec::new();
    for cz in (min.y / cs).floor() as i32..=(max.y / cs).floor() as i32 {
        for cx in (min.x / cs).floor() as i32..=(max.x / cs).floor() as i32 {
            out.push(IVec2::new(cx, cz));
        }
    }
    out
}

fn xz(spot: &LootSpot) -> Vec2 {
    Vec2::new(spot.position.x, spot.position.z)
}

/// The random (LootPlacer) crates of one chunk, before settlement and island/metro extras.
fn random_crates(wgen: &WorldGenerator, coord: IVec2) -> Vec<LootSpot> {
    let (pois, props) = wgen.chunk_contents(coord);
    LootPlacer::place(
        wgen,
        wgen.scatter_config(),
        wgen.poi_config(),
        coord,
        &props,
        &pois,
    )
}

fn in_lake_water(wgen: &WorldGenerator, p: Vec2) -> bool {
    wgen.lake().is_some_and(|lake| lake.shore_distance(p) < 0.0)
}

fn in_river_water(wgen: &WorldGenerator, p: Vec2) -> bool {
    wgen.rivers().water_at(p.x, p.y).is_some()
}

/// Crates the game places in lake or river water, from the chunks that cover the lake.
/// Island crates (`island_` ids, R50-05) are the only ones allowed there: they are placed on purpose.
/// Before R50-11 this also listed random crates; the raw placer still makes them (see the proof below).
#[test]
fn r50_11_no_random_crates_in_water() {
    let wgen = gen_world();
    let mut bad = Vec::new();
    for coord in lake_chunks(&wgen) {
        for spot in wgen.chunk_crates(coord) {
            let p = xz(&spot);
            if (in_lake_water(&wgen, p) || in_river_water(&wgen, p)) && !spot.crate_id.starts_with("island_") {
                bad.push(format!("{} at ({:.1}, {:.1}) y {:.2}", spot.crate_id, p.x, p.y, spot.position.y));
            }
        }
    }
    assert!(bad.is_empty(), "random crates in water: {bad:?}");
}

/// Proof of the cause (kept as a check that the placer's raw output still has the water crates the
/// fix drops): on the real seed-42 lake, the random placer puts crates in lake water.
#[test]
fn r50_11_proof_raw_placer_puts_crates_in_lake_water() {
    let wgen = gen_world();
    let mut in_lake = 0;
    let mut total = 0;
    for coord in lake_chunks(&wgen) {
        for spot in random_crates(&wgen, coord) {
            total += 1;
            if in_lake_water(&wgen, xz(&spot)) {
                in_lake += 1;
            }
        }
    }
    assert!(total > 0, "the lake chunks have random crates");
    assert!(in_lake > 0, "raw placer makes lake-water crates on seed 42 ({in_lake} of {total})");
}

/// After the fix: no crate that the random placer makes may stand in lake or river water,
/// and every random crate on dry land is kept exactly as the placer made it.
#[test]
fn r50_11_dry_random_crates_are_kept_unchanged() {
    let wgen = gen_world();
    for coord in lake_chunks(&wgen) {
        let dry: Vec<LootSpot> = random_crates(&wgen, coord)
            .into_iter()
            .filter(|s| !in_lake_water(&wgen, xz(s)) && !in_river_water(&wgen, xz(s)))
            .collect();
        let all = wgen.chunk_crates(coord);
        for spot in &dry {
            assert!(
                all.iter().any(|c| c == spot),
                "chunk {coord}: dry random crate {} changed or dropped",
                spot.crate_id
            );
        }
    }
}

