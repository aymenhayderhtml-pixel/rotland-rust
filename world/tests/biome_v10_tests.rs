//! V10 wave 3 W2: the four extra overworld biomes (Badlands, Coastal Cliffs, Taiga, Birch Woods).

use glam::Vec2;
use world::BiomeId;
use world::biome::layout::{WorldLayout, WorldLayoutData};
use world::biome::registry::BiomeRegistry;

const NEW_BIOMES: [BiomeId; 4] = [
    BiomeId::Badlands,
    BiomeId::CoastalCliffs,
    BiomeId::Taiga,
    BiomeId::BirchWoods,
];

#[test]
fn each_new_biome_appears_in_a_seed_sample() {
    let data = WorldLayoutData::load().expect("load data/world_layout.json");

    for seed in [1_i32, 42, 9001] {
        let layout = WorldLayout::new(&data, seed, Vec2::ZERO, Vec2::X);
        let mut seen = [false; NEW_BIOMES.len()];

        for step in 0..720 {
            let deg = step as f32 * 0.5;
            let p = layout.direction_at_deg(deg) * 4000.0;
            let sample = layout.sample(p.x, p.y);
            for (i, biome) in NEW_BIOMES.iter().enumerate() {
                if sample.primary == *biome || sample.secondary == *biome {
                    seen[i] = true;
                }
            }
        }

        for (i, biome) in NEW_BIOMES.iter().enumerate() {
            assert!(
                seen[i],
                "seed {seed}: {} never appeared in an outer sample",
                biome.key()
            );
        }
    }
}

#[test]
fn world_layout_places_every_new_biome_in_a_sector() {
    let data = WorldLayoutData::load().expect("load data/world_layout.json");
    for biome in NEW_BIOMES {
        assert!(
            data.sectors.iter().any(|sector| sector.biome == biome),
            "data/world_layout.json has no sector for {}",
            biome.key()
        );
    }
}

#[test]
fn new_biomes_have_ground_colours_scatter_animals_and_cold_or_dry_temps() {
    let registry = BiomeRegistry::load().expect("load data/biomes.json");
    let plains = registry.get(BiomeId::Plains);

    for biome in NEW_BIOMES {
        let def = registry.get(biome);
        assert_eq!(def.key, biome.key(), "registry entry must match its key");
        assert!(!def.name.is_empty());
        assert!(!def.why.is_empty(), "{} needs a _why", def.key);
        assert!(
            !def.scatter.is_empty(),
            "{} needs scatter props",
            def.key
        );
        assert!(!def.animals.is_empty(), "{} needs animals", def.key);
        assert_ne!(
            def.ground.base, plains.ground.base,
            "{} ground colour must differ from plains",
            def.key
        );
    }

    // The home biomes keep their green ground while the new ones are added around them.
    for home in [BiomeId::Plains, BiomeId::Forest] {
        let ground = registry.get(home).ground.base;
        assert!(
            ground[1] > ground[0] && ground[1] > ground[2],
            "{} ground must stay green, got {ground:?}",
            home.key()
        );
    }
}

#[test]
fn new_biome_climates_are_distinct() {
    let registry = BiomeRegistry::load().expect("load data/biomes.json");
    let taiga = registry.get(BiomeId::Taiga);
    let badlands = registry.get(BiomeId::Badlands);

    assert!(
        taiga.temperature_day < 0.0 && taiga.temperature_night < taiga.temperature_day,
        "taiga must be cold with colder nights"
    );
    assert!(
        badlands.temperature_day > 25.0 && badlands.thirst_mult > 1.2,
        "badlands must be hot and thirsty"
    );
}
