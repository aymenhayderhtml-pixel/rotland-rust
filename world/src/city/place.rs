use glam::IVec2;
use crate::city::layout::CityLayout;
use crate::generator::WorldGenerator;
use crate::scatter::PropInstance;

mod props;
mod scatter;

// data: city.json lampSpacing
const LAMP_SPACING: f32 = 24.0;
// data: city.json busStopSpacing
const BUS_STOP_SPACING: f32 = 128.0;
// data: city.json roadWreckSpacing
const ROAD_WRECK_SPACING: f32 = 150.0;
// data: city.json sidewalkWidth
const SIDEWALK_WIDTH: f32 = 1.5;
// data: city.json lampSidewalkInset
const LAMP_SIDEWALK_INSET: f32 = 1.0;
// data: city.json minPropDistance
const MIN_PROP_DISTANCE: f32 = 3.0;
// data: city.json roadWreckOffset
const ROAD_WRECK_OFFSET: f32 = 2.0;
// data: city.json blockSize
const BLOCK_SIZE: f32 = 64.0;

struct WeightedChoice {
    model: &'static str,
    weight: u32,
}

// data: city.json blockers
const BLOCKERS: [WeightedChoice; 4] = [
    WeightedChoice { model: "barricade", weight: 3 },
    WeightedChoice { model: "car_wreck_sedan", weight: 2 },
    WeightedChoice { model: "rubble_pile", weight: 2 },
    WeightedChoice { model: "jersey_barrier", weight: 2 },
];
// data: city.json blockers
const TOTAL_BLOCKER_WEIGHT: u32 = 9;

// data: city.json clutter
const CLUTTER: [WeightedChoice; 9] = [
    WeightedChoice { model: "car_wreck", weight: 2 },
    WeightedChoice { model: "car_wreck_sedan", weight: 2 },
    WeightedChoice { model: "car_wreck_van", weight: 1 },
    WeightedChoice { model: "trash_bags", weight: 3 },
    WeightedChoice { model: "dumpster", weight: 2 },
    WeightedChoice { model: "mailbox", weight: 1 },
    WeightedChoice { model: "sign_fallen", weight: 1 },
    WeightedChoice { model: "tire_pile", weight: 1 },
    WeightedChoice { model: "barrel_rusty", weight: 1 },
];
// data: city.json clutter
const TOTAL_CLUTTER_WEIGHT: u32 = 14;

pub fn is_ground_cover(model: &str) -> bool {
    model.starts_with("grass_")
        || model.starts_with("flowers_")
        || model.starts_with("fern")
        || model.starts_with("mushrooms")
        || model.starts_with("bush")
}

pub fn is_street_prop(model: &str) -> bool {
    model == "street_lamp"
        || model == "bus_stop"
        || model == "fence_broken"
        || model == "barricade"
        || model == "rubble_pile"
        || model == "jersey_barrier"
        || model == "dumpster"
        || model == "trash_bags"
        || model == "mailbox"
        || model == "sign_fallen"
        || model == "tire_pile"
        || model == "barrel_rusty"
        || model.starts_with("car_wreck")
}

/// Generates street props and road wrecks for one chunk.
pub fn place_street_props(
    generator: &WorldGenerator,
    city: &CityLayout,
    coord: IVec2,
) -> Vec<PropInstance> {
    let mut candidates: Vec<PropInstance> = Vec::new();
    props::street_segment_props(generator, city, coord, &mut candidates);
    scatter::outskirts_fences(generator, city, coord, &mut candidates);
    scatter::road_wrecks(generator, city, coord, &mut candidates);
    scatter::dedupe(candidates)
}
