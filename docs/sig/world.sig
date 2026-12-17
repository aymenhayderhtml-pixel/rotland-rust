world/examples/worldmap.rs

world/examples/worldmap/args.rs

world/examples/worldmap/draw.rs

world/examples/worldmap/pixels.rs

world/examples/worldmap/png.rs

world/src/biome/ambient.rs
pub fn ambient_temperature(registry: &BiomeRegistry, sample: &BiomeSample, hour: f32, weather: &WeatherState,) -> f32 // Computes ambient air temperature in degrees Celsius for `sample` at `hour` (0..24)

world/src/biome/layout.rs
pub struct SectorConfig { biome: BiomeId, center_deg: f32 } // One directional outer biome sector in `data/world_layout.json`.
pub struct TierConfig { zombie_mult: f32, loot_rolls_bonus: u32 } // Danger tier scaling entry in `data/world_layout.json`.
pub struct WorldLayoutData { core_radius: f32, blend_band: f32, sectors: Vec<SectorConfig>, sector_blend_deg: f32, warp_deg: f32, warp_frequency: f32, tier_band: f32, tiers: Vec<TierConfig> } // Radial ring, outer sector, border warp, and danger tier configuration from `data/world_layout.json`.
WorldLayoutData::load() -> Result<Self, String> // Loads `data/world_layout.json` via `paths::try_repo_path`.
WorldLayoutData::load_from_file(path: impl AsRef<Path>) -> Result<Self, String> // Loads world layout data from an explicit file path.
WorldLayoutData::from_json(json: &str) -> Result<Self, String> // Parses world layout data from a JSON string.
pub struct BiomeSample { primary: BiomeId, secondary: BiomeId, blend: f32, outer: f32, tier: u8 } // Outer biome sector and danger tier sample at a world `(x, z)` coordinate.
pub struct WorldLayout { data: WorldLayoutData, origin: Vec2, reference_dir: Vec2, warp_noise: GodotNoise, sorted_sectors: Vec<SortedSector> } // Evaluates outer biome sectors, border blending, core blend weight, and danger tiers.
WorldLayout::new(data: &WorldLayoutData, seed: i32, origin: Vec2, reference_dir: Vec2) -> Self // Creates a new layout anchored at `origin` (camp pad center) with `reference_dir` (camp -> Ashford, or `+X`).
WorldLayout::data(&self) -> &WorldLayoutData
WorldLayout::origin(&self) -> Vec2
WorldLayout::reference_dir(&self) -> Vec2
WorldLayout::direction_at_deg(&self, deg: f32) -> Vec2 // Unit XZ direction rotated by `deg` counter-clockwise from `reference_dir` when viewed from above (`+Y` up).
WorldLayout::sample(&self, x: f32, z: f32) -> BiomeSample // Samples the outer biome sector, border blend, core-to-outer weight, and danger tier at `(x, z)`.

world/src/biome/mod.rs
pub mod ambient
pub mod layout
pub mod registry
pub enum BiomeId { Plains, Forest, Desert, Snow, Swamp, Mountains, Badlands, CoastalCliffs, Taiga, BirchWoods } // The ten biomes of the open world. Plains and Forest keep discriminants 0 and 1 for golden
BiomeId::key(self) -> &'static str
BiomeId::from_key(key: &str) -> Option<BiomeId>
BiomeId::index(self) -> usize

world/src/biome/registry.rs
pub struct BiomeGround { base: [u8; 3], alt: [u8; 3], slope: [u8; 3], peak: Option<[u8; 3]>, peak_height: f32 } // Ground RGB colors (0-255) for a biome outside the core circle.
pub struct BiomeHeight { base: f32, amplitude: f32, frequency: f32, octaves: i32, ridged: bool, dune: f32 } // Procedural heightfield parameters for a biome outside the core circle.
pub struct BiomeDef { key: String, name: String, why: String, map_color: [u8; 3], fog_tint: [u8; 3], ground: BiomeGround, height: BiomeHeight, scatter: Vec<ScatterRule>, zombie_density: f32, loot_table: String, animals: Vec<String>, temperature_day: f32, temperature_night: f32, thirst_mult: f32, footstep: String } // Complete data-driven definition for one biome loaded from `data/biomes.json`.
pub struct BiomeRegistry { biomes: [BiomeDef; BiomeId::COUNT] } // Registry holding all biome definitions indexed by `BiomeId`.
BiomeRegistry::load() -> Result<Self, String> // Loads `data/biomes.json` via `paths::try_repo_path`.
BiomeRegistry::load_from_file(path: impl AsRef<Path>) -> Result<Self, String> // Loads a biome registry from an explicit file path.
BiomeRegistry::from_json(json: &str) -> Result<Self, String> // Parses and validates biome definitions from a JSON string, ensuring every biome exists.
BiomeRegistry::get(&self, id: BiomeId) -> &BiomeDef // Returns the biome definition for `id`. Never panics because `from_json` guarantees all keys.

world/src/bunker/config.rs
pub struct BunkerConfig { door_width_m: f32, door_height_m: f32, stair_rise_m: f32, colors: BunkerColors, spaces: Vec<SpaceDef>, links: Vec<LinkDef>, lamps: Vec<LampDef>, props: Vec<PropDef>, loot: Vec<LootDef>, zombies: ZombiesDef, site: SiteConfig } // The whole bunker: wall sizes, rooms, links, lamps, props, loot, zombies and where it stands.
pub struct SpaceDef { id: String, kind: SpaceKind, min: [f32; 3], max: [f32; 3], open_sides: Vec<String> } // One box of the bunker: its id, kind and corners (bunker-local metres).
SpaceDef::min_vec(&self) -> Vec3
SpaceDef::max_vec(&self) -> Vec3
pub struct LinkDef { from: String, to: String } // Two spaces joined by a doorway.
pub struct LampDef { space: String, at: [f32; 3], flicker: bool } // One lamp: in which space, where (bunker-local) and whether it flickers.
pub struct PropDef { model: String, space: String, at: [f32; 3], yaw_deg: f32, solid: bool } // One piece of furniture: model id, space, place (bunker-local), turn and whether it gets a
pub struct LootDef { space: String, at: [f32; 3], table: String, model: Option<String>, count: u32 } // One loot container: space, place, loot table, drawn model and how many rolls it holds.
pub struct ZombiesDef { max_awake: u32, respawn_days: u32, default_kind: String, min_start_dist_m: f32, points: Vec<ZombiePointDef> } // Zombies inside the bunker: awake cap, respawn and the fixed spawn points.
pub struct ZombiePointDef { id: String, space: String, at: [f32; 3], kind: Option<String> } // One spawn point: stable id, space, place and an optional kind override.
pub struct SiteConfig { search_centre: [f32; 2], search_radius_m: f32, step_m: f32, biomes: Vec<String>, max_slope_m: f32, pad_half_m: [f32; 2], pad_blend_m: f32, clear_m: f32 } // Where the hatch goes in the world.
pub struct BunkerColors { room: [u8; 3], corridor: [u8; 3], floor: [u8; 3], ceiling: [u8; 3], stair: [u8; 3], hatch: [u8; 3] } // The bunker's palette (concrete by kind, floors, ceilings, stairs).
BunkerConfig::from_json(text: &str) -> Result<Self, String> // Parses the config from JSON text and checks every id it names.
BunkerConfig::load() -> Result<Self, String> // Loads `data/bunker.json` from the repo.

world/src/bunker/layout.rs
pub enum SpaceKind { Room, Corridor, Stairs, Hatch } // What a space is for (it picks the wall colour and whether stairs are built).
pub struct Space { id: String, kind: SpaceKind, min: Vec3, max: Vec3 } // One box space of the bunker, in bunker-local metres.
Space::centre(&self) -> Vec3
Space::size(&self) -> Vec3
Space::floor_y(&self) -> f32
Space::contains(&self, p: Vec3) -> bool // True when the point is inside the box (faces count as inside).
Space::distance(&self, p: Vec3) -> f32 // Distance from the point to the box (0 inside).
pub struct Link { a: usize, b: usize } // Two spaces joined by a doorway.
pub struct BunkerLayout { spaces: Vec<Space>, links: Vec<Link>, adjacent: Vec<Vec<usize>> } // The whole bunker layout: its spaces, its links and the adjacency lists.
BunkerLayout::new(cfg: &BunkerConfig) -> Self // Builds the layout from the data (the config was validated first).
BunkerLayout::spaces(&self) -> &[Space]
BunkerLayout::links(&self) -> &[Link]
BunkerLayout::neighbours(&self, part: usize) -> &[usize]
BunkerLayout::space_index(&self, id: &str) -> Option<usize> // The space with this id.
BunkerLayout::part_at(&self, p: Vec3) -> Option<usize> // The first space holding the point, if any.
BunkerLayout::distance(&self, p: Vec3) -> f32 // Distance from the point to the nearest space (0 inside one).
BunkerLayout::hops_from(&self, part: usize) -> Vec<usize> // Graph steps from one space to every space (`usize::MAX` when unreachable).
BunkerLayout::all_bounds(&self) -> (Vec3, Vec3) // Bounds (min, max) of the whole bunker.
BunkerLayout::of_kind(&self, kind: SpaceKind) -> Vec<usize> // The spaces of one kind, in data order.

world/src/bunker/mesh.rs
pub struct BunkerBlockMesh { positions: Vec<Vec3>, indices: Vec<u32>, colors: Vec<[u8; 4]>, bounds: (Vec3, Vec3), parts: Vec<usize> } // One space's mesh: triangles facing the air, vertex colours and the part it belongs to.
pub fn build_space(cfg: &BunkerConfig, layout: &BunkerLayout, part: usize) -> BunkerBlockMesh // Builds one space's mesh.

world/src/bunker/mod.rs

world/src/bunker/site.rs
pub struct BunkerSite { origin: Vec3, yaw: f32 } // Placement of the hatch: its world position (y = ground height there) and the yaw.
BunkerSite::to_world(&self, local: Vec3) -> Vec3 // Bunker-local metres to world. Forward is `(-sin yaw, -cos yaw)` (AGENTS.md rule 5), so
BunkerSite::to_local(&self, world: Vec3) -> Vec3 // World metres to bunker-local (the inverse of `to_world`).
BunkerSite::world_xz_bounds(&self, layout: &super::layout::BunkerLayout) -> (Vec2, Vec2) // Axis-aligned world bounds (x, z) of the whole bunker, without margin.
pub struct BunkerPlacement { cfg: BunkerConfig, site: BunkerSite } // The placed bunker: its layout data and where the hatch stands. Stored once on the world generator.
BunkerPlacement::flatten(&self, x: f32, z: f32, natural: f32) -> f32 // Ground height around the hatch: flat inside the pad, blended back to `natural` outside it.
BunkerPlacement::clears_props(&self, x: f32, z: f32) -> bool // True where scattered props (trees, rocks) must not stand: the pad grown a little.
pub struct SiteInputs<'a> { natural: &'a dyn Fn(f32, f32) -> f32, biome: &'a dyn Fn(f32, f32) -> BiomeId, is_blocked: &'a dyn Fn(f32, f32) -> bool, centre: Vec2 } // Terrain answers the search needs, in world metres.
pub struct SiteSearch { site: BunkerSite, fallback: bool, score: f32 } // The chosen site. `fallback` is true when no candidate met every rule (the nearest is used).
pub fn find_site(cfg: &BunkerConfig, seed: i32, inp: &SiteInputs) -> SiteSearch // Finds the hatch. Candidates are grid points in the allowed biomes, nearest first; the flattest

world/src/camp_layout/buildings.rs
pub fn camp_gunsmith_prop(site: &SettlementSite) -> PropInstance // Returns the camp gunsmith workbench prop inside the settlement (present at all gunsmith tiers, 0..=3).
pub fn camp_gunsmith_prop_with_config(site: &SettlementSite, cfg: &CampLayoutConfigData,) -> PropInstance // Returns the camp gunsmith workbench prop using a specific layout configuration.

world/src/camp_layout/mod.rs
pub mod types
pub fn camp_upgrade_props(site: &SettlementSite, levels: CampLevels) -> Vec<PropInstance> // Generates prop instances for all camp upgrades at the given site and levels.
pub fn camp_upgrade_props_with_config(site: &SettlementSite, levels: CampLevels, cfg: &CampLayoutConfigData,) -> Vec<PropInstance> // Generates camp upgrade prop instances using a specific layout configuration.
pub fn camp_upgrade_props_night(site: &SettlementSite, levels: CampLevels, look: CampNightLook, cfg: &CampLayoutConfigData,) -> Vec<PropInstance> // Generates camp upgrade prop instances with wall damage look and siege warning smoke.

world/src/camp_layout/pens.rs
pub enum PenKind { Stable, Kennel } // The two pens a camp can hold.
pub struct PenPlace { centre: Vec3, half: Vec2, yaw: f32 } // Where one pen stands: centre in the world, half sizes of its zone (x, z), and its world yaw.
pub fn camp_pen_place(site: &SettlementSite, cfg: &CampLayoutConfigData, kind: PenKind) -> PenPlace // Places one pen at its layout offset, turned by the camp yaw plus the pen's own yaw.
pub fn camp_pen_props(site: &SettlementSite, cfg: &CampLayoutConfigData) -> Vec<PropInstance> // The stable and kennel prop instances for a camp.

world/src/camp_layout/types.rs

world/src/camp_layout/types/config.rs
pub struct CampLayoutConfigData { wall_radius: f32, wall_section_length: f32, gate_width: f32, gate_opening: f32, tower_radius: f32, tower_corners: Vec<TowerCorner>, guard_tower_corners: HashMap<String, Vec<usize>>, workshop_offset: [f32; 2], workshop_yaw: f32, doctor_offset: [f32; 2], doctor_yaw: f32, mechanic_offset: [f32; 2], mechanic_yaw: f32, stable_offset: [f32; 2], stable_yaw: f32, stable_half: [f32; 2], kennel_offset: [f32; 2], kennel_yaw: f32, kennel_half: [f32; 2], gunsmith_offset: [f32; 2], gunsmith_yaw: f32, tower_wood_platform_y: f32, tower_metal_platform_y: f32, floodlight_corners: Vec<usize>, floodlight_lens: [f32; 3], floodlight_lens_spacing: f32, trader_stall_offset: [f32; 2], trader_stall_yaw: f32, second_stall_offset: [f32; 2], second_stall_yaw: f32, gunsmith_press_offset: [f32; 2], gunsmith_press_yaw: f32, gunsmith_rack_offset: [f32; 2], gunsmith_rack_yaw: f32, gunsmith_canopy_offset: [f32; 2], gunsmith_canopy_yaw: f32, damaged_section_every: usize, breach_gap_coords: Vec<f32>, red_smoke_offset: [f32; 2], settlement_model: String, breached_settlement_model: String } // Configuration layout data loaded from `data/camp_layout.json`.
CampLayoutConfigData::settlement_model_for(&self, wall: WallLook) -> &str // The camp settlement model for a wall look: the breached one only when the walls are Breached.
CampLayoutConfigData::load_from_file(path: impl AsRef<Path>) -> Result<Self, std::io::Error>
CampLayoutConfigData::from_json(json: &str) -> Result<Self, serde_json::Error>
CampLayoutConfigData::load_default() -> Self

world/src/camp_layout/types/defaults.rs

world/src/camp_layout/types/values.rs
pub struct CampLevels { walls: u8, guards: u8, workshop: u8, traders: u8, gunsmith: u8 } // Upgrade levels for the camp lines (pure values so `world` does not depend on `game`).
pub struct TowerCorner { x: f32, z: f32, yaw: f32 } // One tower corner position and local orientation.
pub enum WallLook { Whole, Damaged, Breached } // Visual damage state of the camp perimeter walls.
WallLook::from_hp(hp: f32, max: f32, damaged_below: f32) -> Self // Computes the wall look from current HP, max HP, and the damaged threshold fraction.
pub struct CampNightLook { wall: WallLook, red_smoke: bool } // Visual state of camp walls and the siege warning smoke prop.

world/src/camp_layout/walls.rs
pub fn wall_section_count(wall_radius: f32, section_length: f32, gate_width: f32) -> usize // Computes the number of wall sections in the closed ring (excluding the gate gap).

world/src/city/config.rs
pub enum District { Outskirts, Downtown, Core, Industrial, Park } // District types inside the city.
pub struct BuildingWeight { id: String, weight: u32 } // Building weighted selection definition.
pub struct CityDistrictsData { outskirts: Vec<BuildingWeight>, downtown: Vec<BuildingWeight>, core: Vec<BuildingWeight>, industrial: Vec<BuildingWeight> } // District building tables.
CityDistrictsData::weights_for(&self, district: District) -> &[BuildingWeight]
pub struct CityConfigData { distance_from_camp: f32, blocks: i32, block_size: f32, street_width: f32, avenue_width: f32, avenue_every: i32, blocked_chance: f32, corner_drop_chance: f32, max_slope: f32, direction_tries: i32, core_blocks: i32, outskirts_rings: i32, industrial_strip: [i32; 2], parks: [i32; 2], districts: CityDistrictsData, buildings: HashMap<String, [f32; 2]>, lot_gap: f32, max_lots_per_block: usize } // Shape of data/city.json.
CityConfigData::validate(&self) -> Result<(), String>
CityConfigData::load_from_file(path: impl AsRef<Path>) -> Result<Self, std::io::Error>
CityConfigData::from_json(json: &str) -> Result<Self, serde_json::Error>

world/src/city/ground.rs
pub struct CityGroundData { edge_blend: f32, road_width: f32, road_blend: f32, road_smooth_distance: f32, sidewalk_width: f32, asphalt: [u8; 3], sidewalk: [u8; 3], lot_ground: [u8; 3], dirt: [u8; 3] } // Configuration data loaded from data/city_ground.json.
CityGroundData::load_from_file(path: impl AsRef<Path>) -> Result<Self, std::io::Error>
CityGroundData::from_json(json: &str) -> Result<Self, serde_json::Error>
CityGroundData::validate(&self) -> Result<(), String>
pub struct CityPlane { center: Vec2, half_size: f32, h_center: f32, slope_x: f32, slope_z: f32 } // Cached tilted plane approximating raw height across the city square.
CityPlane::fit(origin: Vec2, size: f32, max_slope: f32, raw_height: &impl Fn(f32, f32) -> f32,) -> Self
CityPlane::height_at(&self, x: f32, z: f32) -> f32
pub struct CityGround { plane: CityPlane, config: CityGroundData, patch: GodotNoise, asphalt: Color, sidewalk: Color, lot_ground: Color, dirt: Color } // City ground flattening and surface painting rules.
CityGround::new(seed: i32, layout: &CityLayout, raw_height: &impl Fn(f32, f32) -> f32, max_slope: f32, config: CityGroundData,) -> Self
CityGround::flatten_city(&self, raw: f32, x: f32, z: f32) -> f32 // Flattens the ground across the city square, blending outside over edge_blend.
CityGround::flatten_road(&self, raw: f32, x: f32, z: f32, road: &[Vec2], settlements: &[SettlementSite], settlement_cfg: &SettlementConfigData, raw_height: &dyn Fn(f32, f32) -> f32,) -> f32 // Flattens along city.road, blending to terrain. Skips inside camp's flat lot.
CityGround::paint(&self, base_color: Color, wx: f32, wz: f32, city: &CityLayout, settlements: &[SettlementSite], settlement_cfg: &SettlementConfigData,) -> Color // Paints streets, sidewalks, non-park blocks, and the camp road.

world/src/city/layout.rs
pub struct CityBlock { coord: IVec2, district: District, present: bool } // One chunk block in the city grid.
pub struct CityLayout { origin: Vec2, size: f32, blocks: Vec<CityBlock>, streets: Vec<StreetSegment>, lots: Vec<CityLot>, entry: Vec2, road: Vec<Vec2> } // The complete city layout.
CityLayout::generate(seed: i32, camp: Vec2, cfg: &CityConfigData, forest_at: impl Fn(Vec2) -> f32,) -> Self // Generates a complete city layout deterministically from a seed and configuration.
CityLayout::contains(&self, p: Vec2) -> bool // True if point p falls within a present city block or on a city street surface.
CityLayout::district_at(&self, p: Vec2) -> Option<District> // District of the present block at point p, or None if outside or dropped.
CityLayout::street_at(&self, p: Vec2) -> Option<&StreetSegment> // Street segment surface covering point p, if any.

world/src/city/lots.rs
pub struct CityLot { building_id: String, center: Vec2, size: Vec2, yaw: f32, district: District } // A placed building lot.
CityLot::aabb(&self) -> (Vec2, Vec2) // Axis-aligned bounding box (min, max).

world/src/city/lots/sides.rs

world/src/city/mod.rs
pub mod config
pub mod ground
pub mod layout
pub mod lots
pub mod place
pub mod streets

world/src/city/place.rs
pub fn is_ground_cover(model: &str) -> bool
pub fn is_street_prop(model: &str) -> bool
pub fn place_street_props(generator: &WorldGenerator, city: &CityLayout, coord: IVec2,) -> Vec<PropInstance> // Generates street props and road wrecks for one chunk.

world/src/city/place/props.rs

world/src/city/place/scatter.rs

world/src/city/streets.rs
pub struct StreetSegment { a: Vec2, b: Vec2, width: f32, blocked: bool, avenue: bool } // A piece of street running along a block boundary.
StreetSegment::contains_point(&self, p: Vec2) -> bool // True if point p is on this street segment's rectangular surface.
StreetSegment::closest_point(&self, p: Vec2) -> Vec2 // Closest point on the segment centerline to point p.

world/src/color.rs
pub struct Color { r: f32, g: f32, b: f32, a: f32 } // RGBA color with float channels, matching Godot's `Color`.
Color::new(r: f32, g: f32, b: f32, a: f32) -> Self
Color::lerp(self, to: Color, weight: f32) -> Self // Linear interpolation between `self` and `to` on all 4 channels, matching Godot's `Color.Lerp`.
Color::to_array(self) -> [f32

world/src/daynight.rs
pub const MAX_SUN_ENERGY: f32
pub const MOON_ENERGY: f32
pub const MOON_COLOR: [f32
pub const SHADOW_MIN_ENERGY: f32
pub const NIGHT_AMBIENT: f32
pub const DAY_AMBIENT: f32
pub const NIGHT_TOP: [f32
pub const NIGHT_HORIZON: [f32
pub const DAY_TOP: [f32
pub const DAY_HORIZON: [f32
pub const DUSK_DAWN_TOP: [f32
pub const DUSK_DAWN_HORIZON: [f32
pub const DUSK_SUNSET_TOP: [f32
pub const DUSK_SUNSET_HORIZON: [f32
pub struct SkyColors { top: [f32; 3], horizon: [f32; 3] } // Sky colours for one moment of the day.
pub fn sun_angle(hour: f32) -> f32 // Angle around the day: 0 at sunrise (06:00), PI/2 at midday, PI at sunset (19:00).
pub fn sun_elevation(hour: f32) -> f32 // Height of the sun above the horizon, from -1 (midnight) to 1 (top of the day).
pub fn sun_direction(hour: f32) -> [f32 // Unit direction from the ground to the sun.
pub fn sun_energy(hour: f32) -> f32 // Sun light energy. Fades out as the sun drops below about -0.3 of its height.
pub fn day_factor(hour: f32) -> f32 // 0 at night, 1 in full daylight.
pub fn sky_at(hour: f32) -> SkyColors // Sky top and horizon colours, blended between key hours.
pub fn sun_color(hour: f32) -> [f32 // Warm sun colour near the horizon, white-ish at the top of the day.
pub struct DayNightLook { sun_angle: f32, sun_elevation: f32, sun_direction: [f32; 3], sun_energy: f32, sun_color: [f32; 3], day_factor: f32, moon_direction: [f32; 3], moon_energy: f32, moon_color: [f32; 3], ambient_energy: f32, sky_top: [f32; 3], sky_horizon: [f32; 3], ground_horizon: [f32; 3], ground_bottom: [f32; 3], fog_color: [f32; 3], shadow_min_energy: f32, shadow_enabled: bool } // All lighting and environment numbers for a single hour.
DayNightLook::at(hour: f32) -> Self

world/src/generator.rs

world/src/generator/chunk.rs
WorldGenerator::mine_cut_cells(&self, coord: IVec2) -> Option<Vec<bool>> // Ground cells cut by the mineral mine in one chunk (32 x 32, row-major like the subway mask).
WorldGenerator::build_chunk_ground(&self, coord: IVec2) -> ChunkGround // Builds the flat-shaded mesh triangles and collision heights for one 64 m chunk.
WorldGenerator::densest_forest_near(&self, spawn: Vec3) -> IVec2 // Densest forest chunk within 300m of spawn, matching BenchmarkPlacement.

world/src/generator/height.rs
WorldGenerator::sample(&self, x: f32, z: f32) -> (f32, f32)
WorldGenerator::height_unpadded(&self, x: f32, z: f32) -> f32 // Height with no POI cabin pads. POI placement reads this, so a pad never moves a POI.
WorldGenerator::height(&self, x: f32, z: f32) -> f32
WorldGenerator::raw_height(&self, x: f32, z: f32) -> f32
WorldGenerator::forest_weight(&self, x: f32, z: f32) -> f32
WorldGenerator::biome(&self, x: f32, z: f32) -> BiomeId

world/src/generator/query.rs
WorldGenerator::seed(&self) -> i32
WorldGenerator::settlements(&self) -> &[SettlementSite]
WorldGenerator::config(&self) -> &SettlementConfigData
WorldGenerator::scatter_config(&self) -> &ScatterConfigData
WorldGenerator::poi_config(&self) -> &PoiConfigData
WorldGenerator::biome_registry(&self) -> &BiomeRegistry
WorldGenerator::world_layout(&self) -> &WorldLayout
WorldGenerator::city(&self) -> Option<&CityLayout>
WorldGenerator::city_ground(&self) -> Option<&CityGround>
WorldGenerator::lake(&self) -> Option<&LakeLayout>
WorldGenerator::towns(&self) -> &[TownSite]
WorldGenerator::roads(&self) -> &RoadNetwork
WorldGenerator::rail(&self) -> &crate::rail::RailLine // R101: the rail loop through the outer towns.
WorldGenerator::rivers(&self) -> &RiverNetwork
WorldGenerator::mine_site(&self) -> Option<&crate::mine::MineSite> // MINE-2A: where the mineral mine stands (None when the world has no mine).
WorldGenerator::mine_placement(&self) -> Option<&crate::mine::MinePlacement> // MINE-2A: the mine's layout data and site.
WorldGenerator::bunker_placement(&self) -> Option<&crate::bunker::BunkerPlacement> // V10 W4B: the Sector 4 Bunker's layout data and hatch site.
WorldGenerator::sewer_placement(&self) -> Option<&crate::sewers::SewerPlacement> // V10 W5 W4C: the New Halden Sewers' layout data and manhole site.
WorldGenerator::town_at(&self, x: f32, z: f32) -> Option<&TownSite> // Returns the town whose circular radius contains `(x, z)`, if any.
WorldGenerator::indoors(&self, x: f32, z: f32) -> bool // True when `(x, z)` lies inside any town building lot or POI building footprint.
WorldGenerator::biome_sample(&self, x: f32, z: f32) -> BiomeSample // Full biome sample: exact legacy Plains/Forest in the core, sector layout outside.
WorldGenerator::tier(&self, x: f32, z: f32) -> u8 // Danger tier: 0 inside the core, 1..=5 in outer rings.
WorldGenerator::disable_cabin_pads(&mut self) // Turns the cabin pads off, to compare terrain with the Godot dump.

world/src/generator/types.rs
pub struct GroundTriangle { positions: [Vec3; 3], normal: Vec3, color: Color } // A flat-shaded triangle with local vertex positions, surface normal, and RGBA color.
pub struct ChunkGround { coord: IVec2, heights: Vec<f32>, triangles: Vec<GroundTriangle>, holes: Option<Vec<bool>> } // The 33x33 height samples and flat-shaded triangle list for one 64m chunk.
pub struct WorldGenerator { seed: i32, config: SettlementConfigData, scatter_config: ScatterConfigData, poi_config: PoiConfigData, biome_registry: BiomeRegistry, layout_data: WorldLayoutData, layout: WorldLayout, origin: Vec2, core_radius_sq: f32, biome: GodotNoise, shape: TerrainShape, paint: TerrainPaint, settlements: Vec<SettlementSite>, city: Option<CityLayout>, city_ground: Option<CityGround>, lake: Option<LakeLayout>, towns: Vec<TownSite>, town_avg_heights: Vec<f32>, roads: RoadNetwork, road_heights: RoadHeightField, rail: RailLine, rail_heights: RailHeightField, rail_data: crate::rail::RailData, rivers: RiverNetwork, crossings: Vec<(Vec2, f32, f32)>, towns_data: crate::towns::TownsData, has_outer: bool, metro: Option<MetroWorld>, poi_pad: PoiPadConfig, cabin_pads_off: bool, mine: Option<crate::mine::MinePlacement>, bunker: Option<crate::bunker::BunkerPlacement>, sewers: Option<crate::sewers::SewerPlacement>, cabin_cache: Mutex<HashMap<IVec2, Arc<Vec<PoiInstance>>>> } // Makes the terrain from a seed, biome registry, world layout, and settlement config.

world/src/generator_contents.rs

world/src/generator_contents/contents.rs
WorldGenerator::chunk_contents(&self, coord: IVec2) -> (Vec<PoiInstance>, Vec<PropInstance>) // POIs and props for one chunk, following BuildChunk rules.

world/src/generator_contents/crates.rs
WorldGenerator::chunk_crates(&self, coord: IVec2) -> Vec<crate::loot::LootSpot> // Loot crate spots for one chunk, following BuildChunk rules.
WorldGenerator::chunk_crates_from(&self, coord: IVec2, pois: &[PoiInstance], props: &[PropInstance],) -> Vec<crate::loot::LootSpot> // Crate spots for one chunk, reusing already-built POIs and props (R31-03).

world/src/generator_contents/extras.rs
WorldGenerator::set_safehouse_ladder_down(down: bool) // Sets the safe house rope ladder state for chunks built from now on (R44).
WorldGenerator::metro_safehouse_extras(&self, coord: IVec2) -> (Vec<PropInstance>, Vec<RooftopNpc>) // The safe house props (shack, bed, chest, sign, rope) and the rooftop camp props and people
WorldGenerator::home_sign_pos(&self) -> Option<Vec3> // The home camp's travel point (R44-05): the camp's respawn point. No prop is placed here
WorldGenerator::metro_climb_extras(&self, coord: IVec2) -> (Vec<ClimbLadder>, Vec<ClimbBox>) // Extra ladders and box colliders for New Halden's climbable towers and rooftop bridges.

world/src/generator_contents/props.rs

world/src/generator_metro.rs
WorldGenerator::attach_metro(&mut self, mut cfg: MetroConfig, look: MetroLook, roads_data: &RoadsData) // Builds New Halden once: site, layout, towers, highway, jam. Call after `attach_outer_world`.
WorldGenerator::metro_world(&self) -> Option<&MetroWorld> // The attached New Halden data, None when the world has no metro city.
WorldGenerator::metro_layout(&self) -> Option<&MetroLayout>
WorldGenerator::metro_highway_field(&self) -> Option<&HighwayHeightField>
WorldGenerator::metro_name_at(&self, x: f32, z: f32) -> Option<&str> // Name of the metro city when `(x, z)` is inside its square, None otherwise.

world/src/generator_world.rs
WorldGenerator::attach_mine(&mut self) // MINE-2A: places the mineral mine once per world, after towns, roads, rivers, lake and metro.
WorldGenerator::attach_bunker(&mut self) // V10 W4B: places the Sector 4 Bunker's hatch once per world, after the mine (it keeps clear of
WorldGenerator::attach_sewers(&mut self) // V10 W5 W4C: places the New Halden Sewers' manhole on the city street nearest the city

world/src/generator_world/construction.rs
WorldGenerator::from_data_dir(seed: i32, data_dir: impl AsRef<std::path::Path>) -> Result<Self, String> // The normal way to make a world: reads settlements, scatter, poi, biomes, world_layout,
WorldGenerator::attach_city(&mut self, cfg: &CityConfigData) // Lays out the ruined city around the camp and orients the outer biome layout toward Ashford.
WorldGenerator::attach_city_with_ground(&mut self, cfg: &CityConfigData, ground_cfg: Option<&CityGroundData>)
WorldGenerator::attach_lake(&mut self, cfg: &LakeConfigData) // Attaches the lake & coast opposite the city (or camp if no city).
WorldGenerator::attach_outer_world(&mut self, towns_data: &TownsData, rivers_data: &RiversData, roads_data: &RoadsData,) // Builds outer towns, rivers, roads, and bridge crossings after camp/city/lake/layout exist.

world/src/generator_world/constructors.rs
WorldGenerator::new(seed: i32, config: SettlementConfigData) -> Self // Terrain only (empty scatter and POI data). Use `from_data_dir` for the real world.
WorldGenerator::with_configs(seed: i32, config: SettlementConfigData, scatter_config: ScatterConfigData, poi_config: PoiConfigData,) -> Self
WorldGenerator::with_all_configs(seed: i32, config: SettlementConfigData, scatter_config: ScatterConfigData, poi_config: PoiConfigData, biome_registry: BiomeRegistry, layout_data: WorldLayoutData,) -> Self

world/src/generator_world/defaults.rs

world/src/generator_world/road_field.rs

world/src/ground_detail.rs
pub struct DetailRule { model: String, density_per_100m2: f32, scale: [f32; 2], radius_m: f32 } // One ground-detail model rule in `data/ground_detail.json`.
pub struct GroundDetailConfigData { cell_m: f32, radius_m: f32, fade_m: f32, max_instances: usize, max_slope: f32, ground_sink: f32, biomes: HashMap<String, Vec<DetailRule>>, density_scale: f32 } // Configuration loaded from `data/ground_detail.json`.
GroundDetailConfigData::rules(&self, biome: BiomeId) -> &[DetailRule]
pub struct GroundDetailConfig
GroundDetailConfig::load_from_file(path: impl AsRef<Path>) -> Result<GroundDetailConfigData, std::io::Error>
GroundDetailConfig::from_json(json: &str) -> Result<GroundDetailConfigData, serde_json::Error>
pub struct DetailInstance { model: String, position: Vec3, yaw: f32, scale: f32, radius_m: f32 } // One placed ground-detail instance.
pub fn place(cell: IVec2, config: &GroundDetailConfigData, biome_at: &dyn Fn(Vec2) -> BiomeId, height_at: &dyn Fn(Vec2) -> f32, blocked: &dyn Fn(Vec2) -> bool, seed: i32,) -> Vec<DetailInstance> // Deterministic, jittered-grid ground detail placement for one `cell_m x cell_m` cell.

world/src/ground_paint.rs
pub struct GroundPaint { patch: GodotNoise, trail: GodotNoise, warp: GodotNoise } // Ground colour variety: lays dry-grass patches, leaf litter, bare dirt,
GroundPaint::new(seed: i32) -> Self
GroundPaint::steepness(normal_y: f32) -> f32 // Slope blend weight shared by core rock painting and outer biome slope painting.
GroundPaint::paint(&self, grass: Color, x: f32, z: f32, forest: f32, normal_y: f32, camp_distance: f32,) -> Color // The final colour of one ground triangle at world (x, z).

world/src/horse_spots.rs
pub struct HerdSpot { herd_uid: u64, center: Vec3, member_offsets: Vec<(u64, Vec3, u8)> } // One deterministic wild horse herd spot: world center + per-member `(wild_uid, offset, coat_idx)`.
pub fn herd_spots_near(world: &WorldGenerator, center_xz: Vec2, radius_m: f32, cfg: &HerdPlaceConfig,) -> Vec<HerdSpot> // Returns all valid wild horse herds whose centers lie within `radius_m` of `center_xz`.

world/src/horse_spots/config.rs
pub struct HerdPlaceConfig { cell_size_m: f32, spawn_chance: f32, herd_min: usize, herd_max: usize, core_margin_m: f32, sight_range_m: f32, road_pad_m: f32, member_min_dist_m: f32, member_max_dist_m: f32, max_slope_deg: f32, lake_shore_pad_m: f32, indoors_pad_m: f32, settlement_clear_pad_m: f32, trail_half_width_m: f32, highway_half_width_m: f32, city_road_half_width_m: f32, cell_edge_pad_m: f32, coat_count: u8, min_spacing_m: f32 } // Placement tuning loaded from `data/horse_herds.json`.
HerdPlaceConfig::from_repo() -> Result<Self, String> // Loads `data/horse_herds.json` via `paths::try_repo_path`.
HerdPlaceConfig::load_from_file(path: impl AsRef<Path>) -> Result<Self, String> // Loads herd placement config from an explicit file path.

world/src/horse_spots/trips.rs
pub struct TripStats { tested: usize, hits: usize, herds: usize } // Counts from `plains_trip_stats`: valid trips tested, trips seeing a herd, and total core herds.
pub fn plains_trip_sight_rate(world: &WorldGenerator, trips: usize, trip_len_m: f32, cfg: &HerdPlaceConfig,) -> f32 // Deterministic fraction of straight `trip_len_m` core-plains trips passing within `cfg.sight_range_m` of a herd.
pub fn plains_trip_stats(world: &WorldGenerator, trips: usize, trip_len_m: f32, cfg: &HerdPlaceConfig,) -> TripStats // Deterministic straight-trip sight counts across core plains (`tested`, `hits`, `herds`).

world/src/horse_spots/util.rs

world/src/hospital/config.rs
pub struct HospitalConfig { id: String, floor_height_m: f32, room_height_m: f32, slab_m: f32, wall_m: f32, door_width_m: f32, door_height_m: f32, portal: [f32; 3], spot_room: String, spot_facing: [f32; 2], entrance: String, rooms: Vec<RoomDef>, doors: Vec<DoorDef>, stairs: Vec<StairDef>, colors: ColorsDef, lamps: LampDef, mesh: MeshDef, prop_place: PropPlaceDef, dress: Vec<RoomDress>, containers: Vec<ContainerRule>, zombies: ZombieDef, site: SiteDef } // The whole hospital: room boxes, doors, stairs, colours, lamps, dressing and spawns.
pub struct RoomDef { id: String, floor: i32, rect: [f32; 4], kind: String } // One room: a box on one floor, `rect` = [minX, minZ, maxX, maxZ] in metres.
pub struct DoorDef { a: String, b: String, offset_m: f32 } // A door between two rooms. `offset_m` shifts it from the middle of the shared wall.
pub struct StairDef { lower: String, upper: String } // A staircase joining a lower room and the room directly above it.
pub struct ColorsDef { wall: [u8; 3], floor: [u8; 3], ceiling: [u8; 3], stair: [u8; 3], shell: [u8; 3] } // Room colours, 0..=255 sRGB.
pub struct LampDef { spacing_m: f32, ceiling_m: f32, flicker_share: f32, flicker_speed: f32 } // Lamp placement and look.
pub struct MeshDef { join_m: f32, gap_m: f32, stair_width_m: [f32; 2], shell_grow_m: f32 } // Wall and stair building tolerances (the `mesh` block).
pub struct PropPlaceDef { jitter_m: f32, min_inset_m: f32, container_inset_m: f32, container_jitter_m: f32, spawn_side_m: f32, edge_margin_m: f32 } // Where furniture, containers and spawns sit in a room (the `propPlace` block).
pub struct RoomDress { kind: String, props: Vec<PropRule> } // Furniture of one room kind.
pub struct PropRule { model: String, count: usize, inset_m: f32 } // `count` pieces of `model`, kept `inset_m` from the walls.
pub struct ContainerRule { kind: String, model: String, count: usize, table: String } // `count` loot containers of `model` in rooms of `kind`, rolling `table`.
pub struct ZombieDef { kind: String, max_awake: u32, respawn_days: u32, spacing_m: f32, inset_m: f32, min_start_dist_m: f32, per_kind: std::collections::BTreeMap<String, u32> } // Zombies inside the hospital.
pub struct SiteDef { town_clearance_m: f32, town_setback_m: f32 } // Where the hospital stands near a town.
HospitalConfig::from_json(text: &str) -> Result<Self, String> // Parses the config from JSON text and checks the room graph.
HospitalConfig::load() -> Result<Self, String> // Loads `data/hospital.json` from the repo.
HospitalConfig::room(&self, id: &str) -> Option<&RoomDef> // The room with this id.

world/src/hospital/layout.rs
pub fn room_floor(cfg: &HospitalConfig, room: &RoomDef) -> f32 // Hospital-local metres to a room's floor height.
pub fn room_bounds(cfg: &HospitalConfig, part: usize) -> (Vec3, Vec3) // The box (min, max) of one room, floor to ceiling.
pub fn part_count(cfg: &HospitalConfig) -> usize // Number of graph parts (the rooms plus the exterior shell).
pub fn shell_part(cfg: &HospitalConfig) -> usize // The exterior shell is its own part after the rooms: drawn from outside only, and no door or
pub fn part_at(cfg: &HospitalConfig, local: Vec3) -> Option<usize> // The room whose box holds the hospital-local point, in data order. The vertical span is one
pub fn part_index(cfg: &HospitalConfig, name: &str) -> Option<usize> // The room with this id (or "shell").
pub fn part_name(cfg: &HospitalConfig, part: usize) -> String // The name of a part.
pub fn neighbours(cfg: &HospitalConfig, part: usize) -> Vec<usize> // Parts joined to this room: its doors and stairs.
pub fn reachable_from(cfg: &HospitalConfig, start: &str) -> Vec<bool> // Per part: can it be reached from `start` by doors and stairs?
pub fn hops_from(cfg: &HospitalConfig, start: usize) -> Vec<usize> // Graph steps from `start` to every part (`usize::MAX` when unreachable).
pub fn are_joined(cfg: &HospitalConfig, a: usize, b: usize) -> bool // True when a door joins the two rooms (on any floor).
pub struct HospitalLayout<'a> { cfg: &'a HospitalConfig } // The room graph through the generic inside-world interface.
HospitalLayout<'a>::new(cfg: &'a HospitalConfig) -> Self

world/src/hospital/mesh.rs
pub struct HospitalBlockMesh { positions: Vec<Vec3>, indices: Vec<u32>, colors: Vec<[f32; 3]>, bounds: (Vec3, Vec3), parts: Vec<usize> } // One mesh block: indexed triangles, one colour per vertex, a box and the parts it touches.
pub fn build_blocks(cfg: &HospitalConfig) -> Vec<HospitalBlockMesh> // Builds one block per room (in data order) plus the exterior shell block last.

world/src/hospital/mod.rs

world/src/hospital/props.rs
pub struct HospitalProp { model: String, part: usize, local: Vec3, yaw: f32 } // One drawn piece of furniture: its model, the room it stands in, where it stands and its yaw.
pub struct ContainerPlace { model: String, table: String, part: usize, local: Vec3, yaw: f32 } // One searchable container: the model drawn, the loot table, the room and where it stands.
pub struct SpawnPoint { id: String, part: usize, local: Vec3 } // One zombie spawn point in hospital-local metres.
pub fn yaw_facing(dx: f32, dz: f32) -> f32 // The yaw that faces (dx, dz): forward = (-sin yaw, -cos yaw), so facing +X is yaw -PI/2.
pub fn dress(cfg: &HospitalConfig, seed: i32) -> Vec<HospitalProp> // The furniture of every room, from the dress rules.
pub fn containers(cfg: &HospitalConfig, seed: i32) -> Vec<ContainerPlace> // The loot containers of every room, from the container rules.
pub fn spawn_points(cfg: &HospitalConfig, seed: i32) -> Vec<SpawnPoint> // Zombie spawn points: `perKind` points of every room kind, spread along the room.
pub fn local_lamps(cfg: &HospitalConfig) -> Vec<Vec3> // Lamp positions in hospital-local metres: one row per room along its long axis, under the ceiling.

world/src/hospital/site.rs
pub struct HospitalSite { origin: Vec3, yaw: f32, biome: BiomeId } // Placement of the hospital: the street door's world position and the yaw.
HospitalSite::to_world(&self, local: Vec3) -> Vec3 // Hospital-local metres to world (forward is `(-sin yaw, -cos yaw)`, AGENTS.md rule 5).
HospitalSite::to_local(&self, world: Vec3) -> Vec3 // World metres to hospital-local (the inverse of `to_world`).
HospitalSite::world_xz_bounds(&self, cfg: &HospitalConfig) -> (Vec2, Vec2) // Axis-aligned world bounds (x, z) of the hospital's rooms.
pub fn footprint(cfg: &HospitalConfig) -> (Vec2, Vec2) // The hospital footprint in local x/z: (min, max).
pub fn place_near_town(towns: &[TownSite], seed: i32, cfg: &HospitalConfig, height: &dyn Fn(f32, f32) -> f32,) -> Option<HospitalSite> // Places the hospital outside one town. The town is picked from the seed; the building stands

world/src/house_interiors.rs
pub struct HouseInteriorsConfig { buildings: BTreeMap<String, HouseInteriorDef> } // Root config of `data/house_interiors.json`.
pub struct HouseInteriorDef { floor_y: f32, furniture: Vec<FurnitureSpot>, loot: Vec<InteriorLootSpot> } // Interior furniture and loot layout for one house type.
pub struct FurnitureSpot { model: String, x: f32, y: f32, yaw: f32, scale: f32 } // One furniture prop in building-local Blender space (`x` right, `y` forward/+Y).
pub struct InteriorLootSpot { id_suffix: String, model: String, table: String, x: f32, y: f32, yaw: f32 } // One searchable loot container inside a furnished house.
pub fn house_interiors_config() -> &'static HouseInteriorsConfig // Loads `data/house_interiors.json` once, falling back to an empty config on error.
pub fn has_building(building_id: &str) -> bool // True when `building_id` has an interior layout in `data/house_interiors.json`.
pub fn place_for_pois(pois: &[PoiInstance]) -> Vec<PropInstance> // Places all interior furniture props for any `pois` whose `building_id` is in `data/house_interiors.json`.
pub fn loot_for_pois(generator: &WorldGenerator, pois: &[PoiInstance]) -> Vec<LootSpot> // Places all interior searchable loot containers for any `pois` in `data/house_interiors.json`.

world/src/inside_world/config.rs
pub struct InsideWorldsConfig { worlds: Vec<InsideWorldDef> } // The whole file: every inside world the game knows.
pub struct InsideWorldDef { id: String, layout: String, portal: [f32; 3], outside_parts: Vec<String>, lamps: InsideLampSettings, draw: InsideDraw, solid: InsideSolid, inside_sdf_m: f32, actor_keep_m: f32 } // One inside world: its portal, the parts seen from outside, its lamps and ranges.
pub struct InsideLampSettings { rgb: [f32; 3], range_m: f32, energy: f32, angle_deg: f32, dynamic: usize } // Lamp settings of an interior (colour, reach and how many lamps light moving things).
pub struct InsideDraw { range_m: f32, uploads_per_frame: usize, visible_hops: usize } // Draw ranges of an interior.
pub struct InsideSolid { range_m: f32, off_extra_m: f32 } // Solid (collider) ranges of an interior.
InsideWorldsConfig::from_json(text: &str) -> Result<Self, String> // Reads the data list from JSON text.
InsideWorldsConfig::from_repo() -> Result<Self, String> // Reads `data/inside_worlds.json` from the repo.
InsideWorldsConfig::world(&self, id: &str) -> Option<&InsideWorldDef> // The world with this id, if any.

world/src/inside_world/layout.rs
pub trait InsideLayout // One interior's layout, as the generic inside mode sees it. The mountain mine implements this
InsideLayout::part_at(&self, local: Vec3) -> Option<usize>
InsideLayout::part_index(&self, name: &str) -> Option<usize>
InsideLayout::part_name(&self, part: usize) -> String
InsideLayout::hops_from(&self, part: usize) -> Vec<usize>

world/src/inside_world/mod.rs

world/src/inside_world/mode.rs
pub struct InsideView { inside: bool, part: Option<usize> } // Where the camera is in an inside world.
pub fn classify(layout: &dyn InsideLayout, outside: &[usize], local: Vec3) -> InsideView // Inside mode for an interior-local point: it is inside when its part is not one of the parts
pub fn resolve_parts(layout: &dyn InsideLayout, names: &[String]) -> Vec<usize> // The part numbers of a list of names; names that are not in the layout are skipped.
pub fn within_hops(parts: &[usize], hops: &[usize], max_hops: usize) -> bool // True when one of the block's parts is at most `max_hops` graph steps away (`hops` per part).
pub fn touches_any(parts: &[usize], set: &[usize]) -> bool // True when the block touches one of the listed parts.

world/src/lake/config.rs
pub struct ShoreNoiseConfig { amplitude: f32, frequency: f32 } // Shore noise configuration for wobbly coastline.
pub struct VillageConfig { count: usize, sizes: Vec<[f32; 2]> } // Fishing village configuration.
pub struct DocksConfig { count: usize, width: f32, length: f32, deck_height: f32 } // Docks and piers configuration.
pub struct IslandConfig { island_side_m: f32, island_away_m: f32, ground_radius_m: f32, beach_width_m: f32, shelf_width_m: f32, rise_m: f32, edge_noise_m: f32, edge_noise_waves: f32, paint_blend_m: f32 } // Lake island configuration (data/lake.json `island`).
pub struct LakeConfigData { distance_from_camp: f32, radius: [f32; 2], shore_noise: ShoreNoiseConfig, beach_width: f32, shallow_width: f32, max_depth: f32, water_level_above_shore: f32, deck_height: f32, water_grid_cell: f32, boat_draft: f32, buoy_draft: f32, village: VillageConfig, docks: DocksConfig, angle_from_city: f32, beach_blend: f32, shore_samples: usize, region_margin: f32, sand: [u8; 3], wet_sand: [u8; 3], lake_bed: [u8; 3], island: Option<IslandConfig> } // Configuration data loaded from data/lake.json.
LakeConfigData::validate(&self) -> Result<(), String>
LakeConfigData::load_from_file(path: impl AsRef<Path>) -> Result<Self, std::io::Error>
LakeConfigData::from_json(json: &str) -> Result<Self, serde_json::Error>

world/src/lake/generate.rs

world/src/lake/height.rs
LakeLayout::sand_color(&self) -> Color
LakeLayout::wet_sand_color(&self) -> Color
LakeLayout::lake_bed_color(&self) -> Color
LakeLayout::ground_height(&self, p: Vec2, raw: f32) -> f32 // Carves the lake bed and flat beach into the terrain, returning the adjusted height.
LakeLayout::paint(&self, base_color: Color, wx: f32, wz: f32) -> Color // Paints the terrain inside the lake region (lake bed, wet sand, dry sand beach).

world/src/lake/island.rs
pub struct Island { centre: Vec2, ground_radius: f32, beach_width: f32, shelf_width: f32, rise: f32, edge_noise: f32, edge_waves: f32, paint_blend: f32 } // One island in the lake, as a pure shape and height rule.
pub fn island_centre(lake_centre: Vec2, dock0_end: Option<Vec2>, cfg: &IslandConfig) -> Vec2 // Island centre, placed relative to dock 0 so it stays off the boat routes in every layout.
pub fn island_from_config(lake_centre: Vec2, dock0_end: Option<Vec2>, cfg: &IslandConfig) -> Island // Builds the island from its config, placed relative to the lake centre and dock 0.
Island::shore_distance(&self, p: Vec2) -> f32 // Signed distance to the island waterline (positive on land, 0 at the waterline).
Island::ground_height(&self, p: Vec2, water_level: f32) -> Option<f32> // Ground height on the island land and its beach. `None` in the water.
Island::shelf_depth(&self, p: Vec2, max_depth: f32) -> f32 // Depth of the island shelf below the water level. Zero on land and at the waterline.
Island::landing_spot(&self, toward: Vec2) -> Vec2 // The waterline point in the direction of `toward`, found by bisection from the centre.
Island::point_out(&self, toward: Vec2, metres: f32) -> Vec2 // A point `metres` beyond the waterline in the direction of `toward`.

world/src/lake/island_content.rs
pub struct YardProp { model: String, local_m: [f32; 2], yaw_deg: f32 } // A fixed prop around the cabin, in the cabin's own frame (x across, z forward).
pub struct WreckEntry { model: String, site: String, angle_deg: f32, loot: String } // One wreck on the island or the lake shore.
pub struct IslandContent { cabin_poi: String, cabin_crates: Vec<[f32; 2]>, cabin_floor_m: f32, cabin_yard: Vec<YardProp>, tree_count: usize, bush_count: usize, rock_count: usize, reed_count: usize, land_margin_m: f32, min_spacing_m: f32, clear_radius_m: f32, path_half_width_m: f32, reed_shore_min_m: f32, reed_shore_max_m: f32, tree_models: Vec<String>, bush_models: Vec<String>, rock_models: Vec<String>, reed_models: Vec<String>, motor_wreck_spot_m: f32, motor_float_spot_m: f32, wreck_depth_m: f32, crate_land_margin_m: f32, beach_boat_m: f32, beach_crate_m: f32, wrecks: Vec<WreckEntry> } // Island content numbers. `Default` is the values of data/island_content.json.
pub fn load_island_content() -> Result<IslandContent, String> // Loads `data/island_content.json` via `paths::try_repo_path`.
pub fn island_content() -> &'static IslandContent // The island content, loaded once. A broken file falls back to the defaults and prints a warning.

world/src/lake/island_loot.rs
pub fn cabin_crate_spots(generator: &WorldGenerator, origin: Vec2, yaw: f32, floor_y: f32, locals: &[[f32 // The crates of one cabin: one per entry of `locals` (cabin frame: x across, z forward), at
pub fn island_cabin_loot(generator: &WorldGenerator, lake: &LakeLayout, content: &IslandContent) -> Vec<LootSpot> // The cabin's containers (inside the cabin walls, one per entry of `cabinCrates`).
pub fn island_wreck_loot(generator: &WorldGenerator, lake: &LakeLayout, content: &IslandContent) -> Vec<LootSpot> // One loot crate per wreck, on dry ground by the nearest beach.
pub fn island_loot_in_chunk(generator: &WorldGenerator, lake: &LakeLayout, coord: IVec2) -> Vec<LootSpot> // The island's crates whose position lies in chunk `coord` (cabin and wrecks).

world/src/lake/island_place.rs
pub fn island_props(generator: &WorldGenerator, lake: &LakeLayout, island: &Island, content: &IslandContent, coord: IVec2,) -> Vec<PropInstance> // Props on the island that belong to one chunk, for a world generator.
pub fn island_props_with(seed: i32, lake: &LakeLayout, island: &Island, content: &IslandContent, height: impl Fn(Vec2) -> f32, coord: IVec2,) -> Vec<PropInstance> // The same as `island_props`, with the world seed and the ground height as inputs (for tests).

world/src/lake/island_spots.rs
pub fn unit(v: Vec2) -> Vec2 // Unit vector (+Y if the input is zero).
pub fn rotate(v: Vec2, deg: f32) -> Vec2 // Rotates `v` counter-clockwise (in the x/z plane) by `deg` degrees.
pub fn chunk_of(p: Vec2) -> IVec2 // The chunk that holds point `p`.
pub fn local_to_world(origin: Vec2, yaw: f32, local: Vec2) -> Vec2 // Converts a point in a prop's frame (x across, z forward) to world x/z.
pub fn dock_point(lake: &LakeLayout, island: &Island) -> Vec2 // Dock 0's end (the lake's first dock), or a point to the +Y side when the lake has no dock.
pub fn cabin_placement(lake: &LakeLayout, island: &Island) -> (Vec2, f32) // The cabin centre (the island centre) and its yaw: the door (negative z) faces dock 0.
pub fn motor_spots(lake: &LakeLayout, island: &Island, content: &IslandContent) -> (Vec2, Vec2) // The motor boat's wreck spot and its floating spot (R50-06a), on the dock-0 side of the island.
pub fn segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 // Distance from `p` to the segment `a`-`b`.
pub struct Keepout { motor_wreck: Vec2, motor_float: Vec2, cabin: Vec2, clear_m: f32, path_half_width_m: f32 } // Where no random prop may stand: the cabin, the motor boat spots, and the strip from the motor
Keepout::new(lake: &LakeLayout, island: &Island, content: &IslandContent) -> Self
Keepout::blocks(&self, p: Vec2) -> bool // True if a random prop at `p` would be in a keep-out zone.
pub struct WreckSite { model: String, position: Vec2, yaw: f32, crate_at: Vec2, loot: String } // One wreck: its model, its place in the water (or on the beach), its yaw, and its one dry crate.
pub fn wreck_sites(lake: &LakeLayout, island: &Island, content: &IslandContent) -> Vec<WreckSite> // The wreck sites in the order of `content.wrecks`. A site that cannot be found is left out.

world/src/lake/layout.rs
pub struct LakeLayout { center: Vec2, radius: Vec2, water_level: f32, shore: Vec<Vec2>, docks: Vec<Dock>, village_lots: Vec<VillageLot>, fishing_spots: Vec<FishingSpot>, config: LakeConfigData, noise: GodotNoise, island: Option<Island> } // Layout and geometry for the lake & coast region.
LakeLayout::generate(seed: i32, camp: Vec2, city_center: Option<Vec2>, cfg: &LakeConfigData, raw_height: impl Fn(Vec2) -> f32,) -> Self // Generates a complete lake layout deterministically from a seed, camp, optional city center, and config.
LakeLayout::outer_shore_distance(&self, p: Vec2) -> f32 // Signed distance to the outer shoreline of the lake, ignoring any island.
LakeLayout::shore_distance(&self, p: Vec2) -> f32 // Signed distance to the shoreline (negative in water, 0 at shore, positive on land).
LakeLayout::depth_at(&self, p: Vec2) -> f32 // Depth below water level (0 at shore line, smoothly growing to maxDepth toward the middle).
LakeLayout::zone_at(&self, p: Vec2) -> LakeZone // Zone classification at position p.
LakeLayout::contains_region(&self, p: Vec2) -> bool // Bounding box check with margin for fast early-outs.
LakeLayout::water_bounds(&self) -> (Vec2, Vec2) // Axis-aligned bounding box of the lake water surface.
LakeLayout::build_water_mesh(&self) -> LakeWaterMesh // Builds a watertight triangle mesh of the lake water surface.

world/src/lake/mesh.rs
pub struct LakeWaterMesh { vertices: Vec<Vec3>, indices: Vec<[u32; 3]> } // A watertight water surface triangle mesh.
LakeWaterMesh::triangle_count(&self) -> usize
LakeWaterMesh::to_triangle_list(&self) -> Vec<Vec3> // Converts the indexed mesh into a non-indexed triangle list of 3D vertices.
pub fn build_lake_water_mesh(lake: &LakeLayout) -> LakeWaterMesh // Generates a watertight water mesh clipped smoothly to the lake shoreline.

world/src/lake/mod.rs
pub mod config
pub mod generate
pub mod height
pub mod island
pub mod island_content
pub mod island_loot
pub mod island_place
pub mod island_spots
pub mod layout
pub mod mesh
pub mod place
pub mod types

world/src/lake/place.rs
pub fn place_lake_props(generator: &WorldGenerator, lake: &LakeLayout, coord: IVec2,) -> Vec<PropInstance> // Places dock sections, dock ends, boats, buoys, and beach props for one chunk.

world/src/lake/types.rs
pub enum LakeZone { Land, Beach, Shallow, Deep } // Zone classification relative to the lake.
pub struct Dock { start: Vec2, end: Vec2, yaw: f32, deck_y: f32 } // A pier or dock starting on land and extending into the water.
Dock::length(&self) -> f32
Dock::forward(&self) -> Vec2
pub struct VillageLot { center: Vec2, size: Vec2, yaw: f32, building_id: String, floor_y: f32 } // A building lot in the fishing village along the shore.
VillageLot::corners(&self) -> [Vec2
VillageLot::aabb(&self) -> (Vec2, Vec2)
VillageLot::overlaps(&self, other: &VillageLot) -> bool
pub enum FishingSpotKind { Dock, Beach } // The kind of fishing spot.
pub struct FishingSpot { position: Vec2, kind: FishingSpotKind } // A placeable fishing spot on a dock or beach.

world/src/lamps.rs
pub enum Kind { Campfire, StreetLamp, BurningCar, Torch } // Which kind of small light a candidate is.
pub struct LampKind { range_m: f32, energy: f32, color: [f32; 3], height_m: f32, head_forward_m: f32, flicker: f32, flicker_speed: f32, broken_share: f32, share: f32, flame_scale: f32, offsets_m: Vec<[f32; 2]> } // One kind of light, from `data/lamps.json`.
pub struct NightFade { day_start: f32, day_end: f32 } // Where the lamps are at night: `day_start` is full daylight (no lamps), `day_end` full night.
pub struct LampsConfig { night_fade: NightFade, candidate_radius_m: f32, broken_salt: u32, campfire: LampKind, street_lamp: LampKind, burning_car: LampKind, torch: LampKind } // The whole of `data/lamps.json`.
LampsConfig::from_repo() -> Result<Self, String> // Reads `data/lamps.json` from the repo.
pub fn torch_bases(fire_ground: Vec3, offsets: &[[f32 // Ground points of the torches around one lit campfire (R77). `fire_ground` is the fire's ground point.
pub fn night_strength(day: f32, fade: &NightFade) -> f32 // Night strength 0..1 from the day factor (1 at full day, 0 at night), smooth between the two.
pub fn hash01(x: f32, z: f32, salt: u32) -> f32 // A cheap deterministic hash of a position and a salt, in 0..1.
pub fn is_broken(pos: Vec3, share: f32, salt: u32) -> bool // True when the lamp at `pos` is broken (no light) for this `share` of lamps.
pub fn is_burning(pos: Vec3, share: f32, salt: u32) -> bool // True when the prop at `pos` burns for this `share` of props (a different salt from the broken hash).
pub fn flicker(time: f32, seed: f32, amount: f32, speed: f32) -> f32 // Flicker multiplier in `[1 - amount, 1 + amount]`, a sum of two sines with a per-light phase.
pub fn falloff(distance: f32, range: f32) -> f32 // Distance falloff of one lamp, the same curve as the lit shader (`lit.wgsl`): zero at the range,
pub fn nearest_within(points: &[Vec3], from: Vec3, max: usize, radius: f32) -> Vec<usize> // Indices of up to `max` points nearest to `from`, within `radius`, nearest first.

world/src/lib.rs
pub mod biome
pub mod bunker
pub mod camp_layout
pub mod city
pub mod color
pub mod daynight
pub mod generator
pub mod ground_detail
pub mod ground_paint
pub mod horse_spots
pub mod hospital
pub mod house_interiors
pub mod inside_world
pub mod lake
pub mod lamps
pub mod loot
pub mod mall
pub mod math
pub mod metro
pub mod mine
pub mod noise
pub mod poi
pub mod poi_pad
pub mod poi_loot
pub mod poi_v10
pub mod rail
pub mod random
pub mod rivers
pub mod roads
pub mod scatter
pub mod seasons
pub mod settlement
pub mod sewers
pub mod terrain_paint
pub mod terrain_shape
pub mod time
pub mod towns
pub mod weather

world/src/loot.rs
pub struct LootSpot { crate_id: String, position: Vec3, yaw: f32, biome: BiomeId, tier: u8, table: Option<String>, model: Option<String> } // Where one loot crate goes in a chunk.
LootSpot::new(crate_id: impl Into<String>, position: Vec3, yaw: f32, biome: BiomeId) -> Self
LootSpot::with_tier(crate_id: impl Into<String>, position: Vec3, yaw: f32, biome: BiomeId, tier: u8,) -> Self
pub struct LootPlacer // Picks loot crate spots for one chunk from seed and rules in scatter.json.
LootPlacer::place(generator: &WorldGenerator, scatter_config: &ScatterConfigData, poi_config: &PoiConfigData, coord: IVec2, props: &[PropInstance], pois: &[PoiInstance],) -> Vec<LootSpot>
WorldGenerator::loot_spot_is_dry(&self, p: Vec2) -> bool // R50-11: a random crate may stand here only on dry land (not in lake or river water).

world/src/mall/config.rs
pub struct MallConfig { id: String, floor_height_m: f32, room_height_m: f32, slab_m: f32, wall_m: f32, door_width_m: f32, door_height_m: f32, portal: [f32; 3], spot_room: String, spot_facing: [f32; 2], entrance: String, rooms: Vec<RoomDef>, doors: Vec<DoorDef>, escalators: Vec<StairDef>, skylight: SkylightDef, balcony: BalconyDef, shop_door_width_m: f32, shop_fronts: HashMap<String, [u8; 3]>, colors: ColorsDef, lamps: LampDef, mesh: MeshDef, prop_place: PropPlaceDef, dress: Vec<RoomDress>, containers: Vec<ContainerRule>, zombies: ZombieDef, site: SiteDef } // The whole mall: room boxes, doors, escalators, colours, lamps, dressing and spawns.
pub struct RoomDef { id: String, floor: i32, rect: [f32; 4], kind: String } // One room: a box on one floor, `rect` = [minX, minZ, maxX, maxZ] in metres.
RoomDef::open_rect(&self, hole: f32) -> [f32 // The open middle of this room: `hole` of its width and depth, centred. Returns
pub struct BalconyDef { room: String, open_room: String, hole: f32, rail_m: f32, rail_thick_m: f32, shaft_lamps: usize } // The balcony ring: the upper atrium floor is open in the middle over the ground atrium.
pub struct DoorDef { a: String, b: String, offset_m: f32 } // A door between two rooms. `offset_m` shifts it from the middle of the shared wall.
pub struct StairDef { lower: String, upper: String } // An escalator joining a lower room and the room directly above it.
pub struct SkylightDef { room: String, hole: f32 } // The broken skylight of the atrium: the ceiling slab is left out in the middle.
pub struct ColorsDef { wall: [u8; 3], floor: [u8; 3], ceiling: [u8; 3], stair: [u8; 3], shell: [u8; 3] } // Room colours, 0..=255 sRGB.
pub struct LampDef { spacing_m: f32, ceiling_m: f32, flicker_share: f32, flicker_speed: f32 } // Lamp placement and look.
pub struct MeshDef { join_m: f32, gap_m: f32, stair_width_m: [f32; 2], shell_grow_m: f32 } // Wall and escalator building tolerances (the `mesh` block).
pub struct PropPlaceDef { jitter_m: f32, min_inset_m: f32, container_inset_m: f32, container_jitter_m: f32, spawn_side_m: f32, edge_margin_m: f32 } // Where furniture, containers and spawns sit in a room (the `propPlace` block).
pub struct RoomDress { kind: String, props: Vec<PropRule> } // Furniture of one room kind.
pub struct PropRule { model: String, count: usize, inset_m: f32 } // `count` pieces of `model`, kept `inset_m` from the walls.
pub struct ContainerRule { kind: String, model: String, count: usize, table: String } // `count` loot containers of `model` in rooms of `kind`, rolling `table`.
pub struct ZombieDef { kind: String, max_awake: u32, respawn_days: u32, spacing_m: f32, inset_m: f32, start_clear_m: f32, per_kind: std::collections::BTreeMap<String, u32> } // Zombies inside the mall.
pub struct SiteDef { town_clearance_m: f32, town_setback_m: f32, city_max_dist_m: f32 } // Where the mall stands (in the city, or near a town when the world has no city).
MallConfig::from_json(text: &str) -> Result<Self, String> // Parses the config from JSON text and checks the room graph.
MallConfig::load() -> Result<Self, String> // Loads `data/mall.json` from the repo.
MallConfig::room(&self, id: &str) -> Option<&RoomDef> // The room with this id.

world/src/mall/layout.rs
pub fn room_floor(cfg: &MallConfig, room: &RoomDef) -> f32 // Mall-local metres to a room's floor height.
pub fn room_bounds(cfg: &MallConfig, part: usize) -> (Vec3, Vec3) // The box (min, max) of one room, floor to ceiling.
pub fn part_count(cfg: &MallConfig) -> usize // Number of graph parts (the rooms plus the exterior shell).
pub fn shell_part(cfg: &MallConfig) -> usize // The exterior shell is its own part after the rooms: drawn from outside only, and no door or
pub fn part_at(cfg: &MallConfig, local: Vec3) -> Option<usize> // The room whose box holds the mall-local point, in data order. The vertical span is one whole
pub fn part_index(cfg: &MallConfig, name: &str) -> Option<usize> // The room with this id (or "shell").
pub fn part_name(cfg: &MallConfig, part: usize) -> String // The name of a part.
pub fn neighbours(cfg: &MallConfig, part: usize) -> Vec<usize> // Parts joined to this room: its doors and escalators.
pub fn reachable_from(cfg: &MallConfig, start: &str) -> Vec<bool> // Per part: can it be reached from `start` by doors and escalators?
pub fn hops_from(cfg: &MallConfig, start: usize) -> Vec<usize> // Graph steps from `start` to every part (`usize::MAX` when unreachable).
pub fn are_joined(cfg: &MallConfig, a: usize, b: usize) -> bool // True when a door or escalator joins the two rooms.
pub fn shop_units(cfg: &MallConfig) -> Vec<usize> // The shop units (rooms that are not the entrance, the atrium, an escalator or rubble).
pub struct MallLayout<'a> { cfg: &'a MallConfig } // The room graph through the generic inside-world interface.
MallLayout<'a>::new(cfg: &'a MallConfig) -> Self

world/src/mall/mesh.rs
pub struct MallBlockMesh { positions: Vec<Vec3>, indices: Vec<u32>, colors: Vec<[f32; 3]>, bounds: (Vec3, Vec3), parts: Vec<usize> } // One mesh block: indexed triangles, one colour per vertex, a box and the parts it touches.
pub fn build_blocks(cfg: &MallConfig) -> Vec<MallBlockMesh> // Builds one block per room (in data order) plus the exterior shell block last.

world/src/mall/mod.rs

world/src/mall/props.rs
pub struct MallProp { model: String, part: usize, local: Vec3, yaw: f32 } // One drawn piece of furniture: its model, the room it stands in, where it stands and its yaw.
pub struct ContainerPlace { model: String, table: String, part: usize, local: Vec3, yaw: f32 } // One searchable container: the model drawn, the loot table, the room and where it stands.
pub struct SpawnPoint { id: String, part: usize, local: Vec3 } // One zombie spawn point in mall-local metres.
pub fn yaw_facing(dx: f32, dz: f32) -> f32 // The yaw that faces (dx, dz): forward = (-sin yaw, -cos yaw), so facing +X is yaw -PI/2.
pub fn dress(cfg: &MallConfig, seed: i32) -> Vec<MallProp> // The furniture of every room, from the dress rules.
pub fn containers(cfg: &MallConfig, seed: i32) -> Vec<ContainerPlace> // The loot containers of every room, from the container rules.
pub fn start_point(cfg: &MallConfig) -> Vec3 // The player start spot in mall-local metres (the middle of `spotRoom`, on its floor).
pub fn spawn_points(cfg: &MallConfig, seed: i32) -> Vec<SpawnPoint> // Zombie spawn points: `perKind` points of every room kind, spread along the room. No point is in
pub fn local_lamps(cfg: &MallConfig) -> Vec<Vec3> // Lamp positions in mall-local metres: one row per room along its long axis, under the ceiling.

world/src/mall/site.rs
pub struct MallSite { origin: Vec3, yaw: f32, biome: BiomeId } // Placement of the mall: the street door's world position and the yaw.
MallSite::to_world(&self, local: Vec3) -> Vec3 // Mall-local metres to world (forward is `(-sin yaw, -cos yaw)`, AGENTS.md rule 5).
MallSite::to_local(&self, world: Vec3) -> Vec3 // World metres to mall-local (the inverse of `to_world`).
MallSite::world_xz_bounds(&self, cfg: &MallConfig) -> (Vec2, Vec2) // Axis-aligned world bounds (x, z) of the mall's rooms.
pub fn footprint(cfg: &MallConfig) -> (Vec2, Vec2) // The mall footprint in local x/z: (min, max).
pub fn place_near_town(towns: &[TownSite], seed: i32, cfg: &MallConfig, height: &dyn Fn(f32, f32) -> f32,) -> Option<MallSite> // Places the mall outside one town. The town is picked from the seed; the building stands
pub fn place_in_city(cfg: &MallConfig, city: &CityLayout, biome: BiomeId, ground: impl Fn(f32, f32) -> f32,) -> Option<MallSite> // Places the mall on the street segment nearest the city centre.

world/src/math.rs
pub fn lerp(from: f32, to: f32, weight: f32) -> f32 // Linear interpolation between `from` and `to` by `weight`.
pub fn smooth_step(from: f32, to: f32, s: f32) -> f32 // Hermite interpolation between `from` and `to`.
pub fn yaw_facing(dir: Vec2) -> f32 // Godot yaw angle in radians whose horizontal forward vector faces `dir` (x, z).
pub fn yaw_forward_xz(yaw: f32) -> Vec2 // Flat XZ forward unit vector for a given Godot yaw angle in radians.
pub fn yaw_for_x(dir: Vec2) -> f32 // Godot yaw in radians that turns model `+X` onto `dir` in world XZ.
pub fn right_of(d: Vec2) -> Vec2 // Right-hand perpendicular vector on the XZ plane (`Vec2.y` is world Z).

world/src/metro/army_line.rs
pub const ARMY_LINE_DATA: &str // Project path of the layout data.
pub const ARMY_LINE_POI_ID: &str // The one army-line POI (its zombie spawn points come from `data/poi.json`, R42-07).
pub const ARMY_LINE_POI_TABLE: &str // Loot table of that POI. // data: loot_tables.json metro_army
pub struct ArmyLineSite { origin: Vec2, dir: Vec2, yaw: f32, strip: Vec<(i32, i32)> } // Where the army line sits: `origin` is the strip centre point on its avenue (world XZ),
ArmyLineSite::to_world(&self, x: f32, z: f32) -> Vec2 // Local data `(x, z)` to world XZ: `x` along `dir`, `z` across it toward the strip.
pub fn army_line_yaw(site: &ArmyLineSite, data_yaw: f32) -> f32 // World yaw for a prop's data yaw (0 = the prop's front points up the avenue, `+x`).
pub fn army_line_site(layout: &MetroLayout) -> Option<ArmyLineSite> // Finds the avenue (or, failing that, the plain street) along the reserved `army_line` strip's
pub fn army_line_spawn_offsets() -> Vec<Vec3> // POI-local zombie spawn offsets for `metro_army_line` (which has no building `.glb`), derived
pub fn army_line_blocked_points(metro: &MetroWorld) -> Vec<Vec2> // The barrier wall plane plus its two ends: points herds and the car-wall placement must avoid.
pub fn army_line_in_chunk(metro: &MetroWorld, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32,) -> PlaceChunk // Every army-line POI, prop and crate whose centre falls in `chunk`, at `height(x, z) + data y`.
pub struct ArmyProp { x: f32, y: f32, z: f32, yaw: f32, model: String, scale: f32, len: f32 } // One prop entry of `data/places/army_line.json`. `len` is the model's length along its own
pub struct ArmyCrate { x: f32, y: f32, z: f32, yaw: f32, model: String, table: String } // One loot container entry (`army_crate` with `metro_army`, `med_cabinet` with `metro_medical`).
pub struct ArmyLineLayout { barrier_x: f32, barrier_models: Vec<String>, props: Vec<ArmyProp>, crates: Vec<ArmyCrate> } // The whole army-line layout as data.
pub fn load_army_line(json: &str) -> Result<ArmyLineLayout, String> // Parses an `army_line.json` string.
pub fn validate_army_line(layout: &ArmyLineLayout) -> Result<(), String> // Checks that the data file has entries and no empty model names.
pub fn default_army_line() -> &'static ArmyLineLayout // Cached layout loaded from `data/places/army_line.json`.

world/src/metro/climb.rs

world/src/metro/climb/chunk.rs
pub fn climb_in_chunk(metro: &MetroWorld, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32,) -> ClimbChunk // Emits stairwell modules, floor numbers, lobby sign, stop-floor POIs, hatch and mast for `chunk`.
pub fn climb_in_chunk_with<'a>(metro: &MetroWorld, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32, floor_crates: &dyn Fn(&str) -> &'a [FloorCrateEntry],) -> ClimbChunk // Same as `climb_in_chunk`, with an explicit lookup for stop-floor interior crates (R43-04).

world/src/metro/climb/config.rs
pub struct FloorCrateEntry { x: f32, y: f32, z: f32, yaw: f32, model: String, table: Option<String> } // One crate entry for a stop-off floor interior (`data/climb_floors.json`, R43-04).
pub struct ClimbTowersCount { midtown: usize, core: usize }
pub struct StopFloorsConfig { midtown: usize, core: usize, landmark: usize }
pub struct StopKindWeight { kind: StopKind, weight: f32 }
pub struct MastConfig { platform_y: f32, platform_half: f32, ladder_foot: [f32; 2], ladder_top: [f32; 2] }
pub struct ClimbConfig { towers: ClimbTowersCount, min_size: u32, min_spacing_blocks: i32, stop_floors: StopFloorsConfig, stop_kinds: Vec<StopKindWeight>, stair_b_chance: f32, stair_zombie_chance: f32, shaft_centre_z_share: f32, shaft_size: [f32; 2], hatch: [f32; 2], lobby_desk: [f32; 2], mast: MastConfig } // Climb configuration (`climb` in `data/metro.json`).

world/src/metro/climb/stops.rs

world/src/metro/climb/towers.rs
pub fn roof_deck_y(t: &TowerSpot, style: &StyleDef, ground_y: f32) -> f32 // Walkable roof deck height in world space (`ground_y` + local deck height).
pub fn climb_towers(metro: &MetroWorld) -> Vec<ClimbTower> // Picks the 5 climbable towers (2 Midtown, 2 Core + tallest landmark), memoised per layout.

world/src/metro/climb/types.rs
pub enum ClimbKind { Midtown, Core, Landmark } // District / role of a climbable tower.
pub enum StopKind { Office, Flat, Camp } // Interior theme of a stop-off floor.
StopKind::key(self) -> &'static str
pub struct ClimbTower { tower: usize, kind: ClimbKind, stop_floors: Vec<u32>, stop_kinds: Vec<StopKind>, deck_y: f32 } // One climbable tower in the city: its index, kind, stop-off floors and local deck height.
pub struct ClimbLadder { foot: Vec3, deck: Vec3, id: String } // One vertical ladder rail emitted by a climbable tower or rooftop link.
pub struct ClimbBox { centre: Vec3, yaw: f32, half: Vec3 } // Extra world-space box collider (e.g. the landmark mast platform and rails).
pub struct ClimbChunk { pois: Vec<PoiInstance>, props: Vec<PropInstance>, crates: Vec<LootSpot>, ladders: Vec<ClimbLadder>, boxes: Vec<ClimbBox> } // Chunk contents emitted by climbable towers, rooftops or fire escapes.

world/src/metro/climb_hulls.rs
pub fn climb_hull_boxes(t: &TowerSpot, style: &StyleDef, plan: &ClimbTower) -> Vec<[Vec3 // Tower-local `[min, max]` boxes from `baseHeight` to `roof_deck_y(t, style, 0.0)`.

world/src/metro/config.rs

world/src/metro/config/rooftops.rs
pub struct ParapetTopConfig { brick: f32, stone: f32, glass: f32, slab: f32, deco: f32 } // Parapet top heights above each style's roof deck (`rooftops.parapetTop` in `data/metro.json`).
ParapetTopConfig::for_style(&self, style: crate::metro::styles::TowerStyle) -> f32 // Parapet height above the roof deck for `style`.
pub struct RooftopsConfig { max_gap_m: f32, min_overlap_m: f32, max_drop_m: f32, flat_step_m: f32, links_per_tower: usize, plank_lengths: Vec<u32>, parapet_top: ParapetTopConfig } // Settings for rooftop plank bridges and ladders (`rooftops` in `data/metro.json`).
pub struct FireEscapesConfig { count: usize, districts: Vec<String>, max_floors: u32, min_spacing_blocks: i32 } // Settings for walkable brick fire escapes (`fireEscapes` in `data/metro.json`).

world/src/metro/config/types.rs
pub struct DistrictsConfig { edge_rings: i32, midtown_rings: i32, core_blocks: i32 } // Ring sizes of the city, counted in blocks from the outer edge inward.
pub struct ReservedArea { kind: Reserved, ix: i32, iz: i32, w: i32, h: i32 } // A rectangle of blocks (from block `ix`, `iz`, `w` wide, `h` high) held for one reserved kind.
pub struct DistrictTowers { floors: [u32; 2], footprint: [f32; 2] } // Tower floors (min, max) and footprint (min, max metres) for one district.
pub struct SetbackSpec { at_floor: f32, footprint_share: f32 } // One setback step on a landmark tower (`towers.setbacks`).
pub struct LobbyProp { model: String, x: f32, z: f32, yaw: f32 } // One prop inside a tower's ground-floor lobby (`towers.lobbyProps`).
pub struct TowersConfig { edge: DistrictTowers, midtown: DistrictTowers, core: DistrictTowers, floor_height: f32, landmark_count: [usize; 2], landmark_floors: [u32; 2], lot_gap: f32, max_lots_per_block: usize, lod0_distance: f32, setbacks: Vec<SetbackSpec>, lobby_props: Vec<LobbyProp>, damaged_share: f32 } // Tower heights, footprints and landmark counts (`towers` in `data/metro.json`).
pub struct HighwayConfig { highway_width: f32, median_width: f32, lanes: u32, shoulder_width: f32, height_smooth_m: f32, flatten_edge_m: f32, town_setback_m: f32, city_blend_m: f32 } // The wide highway from the nearest town into the city (`highway` in `data/metro.json`).
pub struct WeightedModel { id: String, weight: u32 } // A model id with its relative pick weight.
pub struct JamConfig { jam_length: f32, car_spacing_m: [f32; 2], car_models: Vec<WeightedModel>, bus_count: [usize; 2], army_truck_count: [usize; 2], body_chance: f32, luggage_chance: f32, burnt_chance: f32, inbound_chance: f32, avenue_jam_chance: f32, shoulder_body_chance: f32, lane_width_m: f32, yaw_jitter_deg: f32, luggage_offset_m: [f32; 2], clothes_spill_chance: f32, seat_offsets: HashMap<String, Vec<[f32; 3]>> } // The evacuation traffic jam on the highway (`jam` in `data/metro.json`).
pub struct SkylineConfig { skyline_distance: f32, tris_per_tower: usize } // Far skyline settings (`skyline` in `data/metro.json`).
pub struct MetroConfig { key: String, name: String, center_distance: f32, angle_jitter_deg: f32, size_blocks: i32, block_size: f32, street_width: f32, avenue_width: f32, avenue_every: i32, corner_drop_chance: f32, skirt_width: f32, districts: DistrictsConfig, reserved: Vec<ReservedArea>, towers: TowersConfig, highway: HighwayConfig, jam: JamConfig, skyline: SkylineConfig, herds: HerdsConfig, life: crate::metro::life::LifeConfig, loot: crate::metro::loot::MetroLootConfig, climb: crate::metro::climb::ClimbConfig, rooftops: RooftopsConfig, fire_escapes: FireEscapesConfig, reference_dir: Vec2 } // Everything about New Halden, read from `data/metro.json`.
MetroConfig::from_json(json: &str) -> Result<Self, String> // Parses and validates a `metro.json` string.
MetroConfig::load_from_file(path: impl AsRef<Path>) -> Result<Self, String> // Reads and validates a `metro.json` file.

world/src/metro/config/validate.rs
MetroConfig::validate(&self) -> Result<(), String> // Checks every field that the layout code relies on.

world/src/metro/curbs.rs
pub struct CurbTri { positions: [Vec3; 3], normal: Vec3, color: [u8; 3] } // One world-space triangle of the raised curb/sidewalk mesh (clockwise seen from `normal`).
pub fn build_curbs(layout: &MetroLayout, look: &MetroLook) -> Vec<CurbTri> // Builds the raised sidewalk and curb triangles for the whole city in world space.
pub fn build_curbs_in_chunk(layout: &MetroLayout, look: &MetroLook, coord: IVec2, chunk_size: f32,) -> Vec<CurbTri> // Builds the raised sidewalk and curb triangles belonging to chunk `coord` in world space.

world/src/metro/curbs/emit.rs

world/src/metro/damage.rs
pub struct DamageConfig { fallen_length_m: [f32; 2], fallen_width_m: f32, fallen_district: MetroDistrict, leaning_district: MetroDistrict, leaning_min_size: u32, burnt_district: MetroDistrict, burnt_min_towers: usize, burnt_car_count: [usize; 2], ash_patches_per_tower: usize, rubble_fields_per_site: usize } // Settings for the three damage set pieces (`damage` in `data/metro.json`).
pub fn load_damage(json: &str) -> Result<DamageConfig, String> // Parses and validates the top-level `damage` object from a `metro.json` string.
pub fn validate_damage(cfg: &DamageConfig) -> Result<(), String> // Validates ranges and minimums in a `DamageConfig`.
pub fn default_damage() -> &'static DamageConfig // Cached `DamageConfig` loaded from `data/metro.json` (with `#[serde(default)]` fallback).
pub struct Site { block: (i32, i32), pos: Vec2, yaw: f32 } // Placement of a single damaged-tower site in world XZ.
pub struct DamageSites { fallen: Site, leaning: Site, burnt_block: (i32, i32), replaced_towers: Vec<usize> } // Selected damage locations and replaced tower indices for one city.
DamageSites::tower_is_replaced(&self, tower_index: usize) -> bool // True when `tower_index` is replaced by the fallen or leaning set piece (or crushed by it).
DamageSites::tower_is_burnt(&self, block: (i32, i32)) -> bool // True when `block` `(ix, iz)` is the burnt-out block.
pub fn damage_sites(layout: &MetroLayout, towers: &[TowerSpot], cfg: &DamageConfig) -> DamageSites // Deterministically picks the fallen tower, leaning tower, burnt block, and replaced towers.

world/src/metro/damage_burnt.rs
pub struct SootSheet { pos: Vec2, y: f32, yaw: f32, scale: f32 } // One soot sheet: ground position, height above the tower ground, yaw and uniform scale.
pub fn soot_sheets(spot: &TowerSpot) -> Vec<SootSheet> // Soot sheets for one burnt tower: one row per floor (base included), four faces per row.

world/src/metro/damage_props.rs
pub fn damage_props_in_chunk(metro: &MetroWorld, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32,) -> Vec<PropInstance> // Returns the damage props whose centre falls in `chunk`, placed at `height(x, z)`.

world/src/metro/fire_escapes.rs
pub fn fire_escape_towers(metro: &MetroWorld) -> Vec<usize> // Picks `fireEscapes.count` brick towers in the configured districts, spread by `minSpacingBlocks`.
pub fn fire_escape_ladders(metro: &MetroWorld, idx: usize) -> Vec<ClimbLadder> // Returns the drop ladder (street -> first landing) and roof ladder (top landing -> deck)

world/src/metro/herds.rs
pub struct HerdsDistrictCount { edge: usize, midtown: usize, core: usize } // Herd counts per New Halden district (`herds.count` in `data/metro.json`).
pub struct HerdsConfig { count: HerdsDistrictCount, size: [u32; 2], speed: f32, route_legs: [usize; 2], active_radius: f32, despawn_radius: f32, spread_m: f32, column_per_zombie_m: f32, aggro_share: f32 } // Settings for avenue zombie herds (`herds` in `data/metro.json`).
HerdsConfig::validate(&self) -> Result<(), String> // Checks that herd counts, ranges, speed and radii are valid.
pub struct HerdRoute { id: u32, points: Vec<Vec2>, size: u32, speed: f32, zone: MetroDistrict } // A closed-loop walking route for one street herd (world XZ points).
pub fn herd_routes(layout: &MetroLayout, cfg: &HerdsConfig, seed: u64) -> Vec<HerdRoute> // Generates deterministic closed-loop herd routes per district.
pub fn herd_routes_avoiding(layout: &MetroLayout, cfg: &HerdsConfig, blocked_world_points: &[Vec2], seed: u64,) -> Vec<HerdRoute> // Generates closed-loop herd routes while avoiding world XZ points on blocked street segments
pub fn route_pos(route: &HerdRoute, time_s: f64) -> (Vec2, f32) // Returns `(world_xz, yaw)` on `route` at `time_s` (looped, Godot yaw: forward = `(-sin yaw, -cos yaw)`).

world/src/metro/herds_grid.rs

world/src/metro/herds_route.rs

world/src/metro/highway.rs
pub mod height
pub struct Highway { from_town: String, points: Vec<Vec2>, width: f32 } // The planned highway: a polyline from `from_town` to the city edge.
pub fn plan_highway(site: &MetroSite, towns: &[TownSite], roads_cfg: &RoadsData, cfg: &MetroConfig,) -> Highway // Plans the highway from the nearer of Blackwater or Frostmere (or the nearest town when

world/src/metro/highway_height.rs
pub struct HighwayHeightField { points: Vec<Vec2>, heights: Vec<f32>, half_width: f32, shoulder_m: f32, flatten_edge_m: f32, reach: f32, cells: HashMap<(i32, i32), Vec<usize>> } // Road surface height along a planned highway, with a grid for fast lookups.
HighwayHeightField::build(highway: &Highway, site_ground_y: f32, base_height: &dyn Fn(f32, f32) -> f32, cfg: &MetroConfig,) -> Self // Builds the surface. `base_height` is the raw terrain height (town interiors at their
HighwayHeightField::height_at(&self, p: Vec2) -> Option<f32> // Road surface height at `p` when `p` is on the highway or its shoulder, else `None`.
HighwayHeightField::flatten(&self, raw: f32, p: Vec2) -> f32 // Terrain height at `p` after the highway's flattening: the road surface on the road, easing
HighwayHeightField::surface_weight(&self, p: Vec2) -> f32 // 1 on the highway surface, easing to 0 over `flattenEdgeM` (0 away from the highway).
pub fn highway_height_at(field: &HighwayHeightField, p: Vec2) -> Option<f32> // Free wrapper: the road surface height at `p`, or `None` off the highway.

world/src/metro/jam.rs
pub struct JamProp { model: String, pos: Vec3, yaw: f32, pitch: f32, roll: f32 } // One jam prop in site-world XZ. `pos.y` is 0 for ground props; bodies store their seat height
pub fn plan_jam(highway: &Highway, layout: &MetroLayout, cfg: &MetroConfig) -> Vec<JamProp> // Plans the whole evacuation jam for one highway and city. Same inputs, same output.

world/src/metro/jam_chunks.rs
pub fn jam_props_in_chunk(plan: &[JamProp], coord: IVec2, height: &dyn Fn(f32, f32) -> f32,) -> Vec<PropInstance> // The jam props whose XZ falls in `coord`. Y is `height(x, z)` plus the plan's own `pos.y`

world/src/metro/jam_vehicles.rs

world/src/metro/layout.rs
pub enum MetroDistrict { Edge, Midtown, Core } // Ring a block belongs to (outer ring first).
pub enum Reserved { Park, Stadium, Hospital, Police, FireStation, ArmyLine, SafeHouseTower, Subway } // Kinds of reserved block groups (later rounds fill them with real buildings).
pub struct MetroBlock { ix: i32, iz: i32, rect: (Vec2, Vec2), district: MetroDistrict, reserved: Option<Reserved> } // One present block of the grid (one chunk-sized cell).
pub struct MetroStreet { a: Vec2, b: Vec2, width: f32, avenue: bool } // A straight street surface on a grid line (site-local centreline from `a` to `b`).
MetroStreet::contains_point(&self, p: Vec2) -> bool // True if `p` (site-local) is on this street's rectangular surface.
MetroStreet::closest_point(&self, p: Vec2) -> Vec2 // Closest point on the centreline to `p` (site-local).
pub struct MetroLayout { site: MetroSite, blocks: Vec<MetroBlock>, streets: Vec<MetroStreet>, n: i32, block_size: f32, skirt_width: f32, grid: Vec<Option<usize>> } // The full New Halden layout. Build once with `MetroLayout::generate`.
MetroLayout::generate(site: MetroSite, cfg: &MetroConfig) -> MetroLayout // Builds the grid for `site` (deterministic for a given key and centre).
MetroLayout::block_at(&self, ix: i32, iz: i32) -> Option<&MetroBlock> // The present block at grid cell `(ix, iz)`, if any.
MetroLayout::block_at_point(&self, p: Vec2) -> Option<&MetroBlock> // The present block containing world point `p`, if any.
MetroLayout::district_at(&self, p: Vec2) -> Option<MetroDistrict> // District of the present block at `p`, or None outside the blocks.
MetroLayout::street_at(&self, p: Vec2) -> Option<&MetroStreet> // The street surface covering world point `p`, if any.
MetroLayout::contains(&self, p: Vec2) -> bool // True on a present block or a street surface.
MetroLayout::near(&self, p: Vec2) -> bool // True within `skirtWidth` of the city square: the cheap gate before any per-street test.
MetroLayout::height_at(&self, p: Vec2) -> Option<f32> // Flat city ground height inside the square, None outside.
MetroLayout::flatten(&self, raw: f32, p: Vec2) -> f32 // Terrain height with the city flattened: flat inside, a smooth blend over the skirt, raw outside.

world/src/metro/life.rs
pub enum FlapKind { Flag, Plastic } // Kind of animated wind flapper (`Flapper`).
pub struct Flapper { kind: FlapKind, pos: Vec3, yaw: f32, scale: f32, phase: f32 } // One animated flag or plastic tarp placed in New Halden.
pub enum PerchKind { Roof, Wire, Car, Body, Street } // Anchor kind for a crow flock perch (`CrowPerch`).
pub struct CrowPerch { pos: Vec3, yaw: f32, kind: PerchKind, count: u8 } // One crow flock perch in New Halden.
pub fn life_props_in_chunk(metro: &MetroWorld, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32,) -> Vec<PropInstance> // Static silent-life props (`power_pole*`, `power_wire_*`, `billboard_*`, `flag_pole_wall`)
pub fn flappers_in_chunk(metro: &MetroWorld, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32,) -> Vec<Flapper> // Animated flags and plastic sheets whose XZ position falls inside `chunk`.
pub fn crow_perches_in_chunk(metro: &MetroWorld, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32,) -> Vec<CrowPerch> // Crow flock perches whose XZ position falls inside `chunk`.

world/src/metro/life_billboards.rs

world/src/metro/life_config.rs
pub struct CrowPerchChance { edge: f32, midtown: f32, core: f32 } // Per-district crow perch probability per 64 m block (`data/metro.json` `life.crowPerchChance`).
CrowPerchChance::for_district(&self, d: MetroDistrict) -> f32
pub struct LifeConfig { pole_spacing_m: f32, pole_avenue_share: f32, pole_fallen_chance: f32, pole_leaning_chance: f32, billboard_roof_chance: f32, billboard_street_chance: f32, flag_chance: f32, plastic_chance: f32, crow_perch_chance: CrowPerchChance, crows_per_perch: [u8; 2] } // Silent life settings loaded from `data/metro.json` `life`.
LifeConfig::validate(&self) -> Result<(), String> // Validates probabilities and ranges.
pub fn load_life(json: &str) -> Result<LifeConfig, String> // Parses and validates the top-level `life` object from a `metro.json` string.
pub fn default_life() -> &'static LifeConfig // Cached `LifeConfig` loaded from `data/metro.json` (falls back to `LifeConfig::default()`).

world/src/metro/life_flags.rs

world/src/metro/life_helpers.rs

world/src/metro/life_perches.rs

world/src/metro/life_wires.rs
pub enum PoleState { Standing, Leaning, Fallen }
pub struct PlannedPole { pos: Vec2, yaw: f32, state: PoleState }

world/src/metro/loot.rs
pub struct DistrictChances { edge: f32, midtown: f32, core: f32 } // Per-district chances (`lobbyChance`, `medicalChance` in `data/metro.json` `loot`).
pub struct ArmyCachesConfig { midtown: usize, core: usize } // Fixed army cache counts per district (`armyCaches` in `data/metro.json` `loot`).
pub struct MetroLootConfig { lobby_chance: DistrictChances, medical_chance: DistrictChances, army_caches: ArmyCachesConfig, camp_stash: f32, car_trunk_chance: f32 } // District loot placement settings (`loot` in `data/metro.json`).
pub fn default_loot_config() -> &'static MetroLootConfig // Cached `MetroLootConfig` loaded from `data/metro.json` (falls back to `Default`).
pub fn metro_loot_in_chunk(metro: &MetroWorld, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32, seed: u64,) -> Vec<LootSpot> // Places New Halden loot spots inside `chunk` using `data/metro.json` `loot` settings.
pub fn metro_loot_in_chunk_with_config(metro: &MetroWorld, cfg: &MetroLootConfig, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32, seed: u64,) -> Vec<LootSpot> // Places New Halden loot spots inside `chunk` with an explicit `MetroLootConfig`.

world/src/metro/loot_helpers.rs

world/src/metro/mod.rs
pub mod config
pub mod curbs
pub mod damage
pub mod damage_burnt
pub mod herds
pub mod layout
pub mod life
pub mod life_wires
pub mod loot
pub mod overgrowth
pub mod place
pub mod places
pub mod places_floor
pub mod army_line
pub mod stadium
pub mod park
pub mod park_scatter
pub mod park_strips
pub mod climb
pub mod safehouse
pub mod fire_escapes
pub mod rooftops
pub mod styles
pub mod tower_parts
pub mod towers
pub mod subway
pub mod subway_cut
pub mod subway_walk
pub mod subway_wall_solids
pub mod subway_loot
pub mod subway_zombies
pub mod subway_props
pub mod tunnel
pub mod tunnel_path
pub mod tunnel_walk
pub mod tunnel_props
pub mod tunnel_loot
pub mod tunnel_zombies
pub mod traces
pub mod highway
pub mod jam
pub mod jam_chunks
pub mod paint
pub mod state

world/src/metro/overgrowth.rs
pub struct DistrictOvergrowth { crack_weeds_per_block: usize, street_tree_chance: f32, moss_per_block: usize, lot_shrubs_per_block: usize, lot_trees_per_block: usize, lot_grass_per_block: usize, vine_tower_chance: f32, roof_bush_chance: f32 } // Per-district overgrowth counts and spawn probabilities per 64 m block (`data/metro.json` `overgrowth`).
pub struct OvergrowthConfig { edge: DistrictOvergrowth, midtown: DistrictOvergrowth, core: DistrictOvergrowth, vine_spacing_m: f32, crack_weed_length_m: f32, street_tree_spacing_m: f32, crack_weed_curb_offset_m: f32, street_tree_curb_offset_m: [f32; 2], lot_tower_clearance_m: f32, vine_half_depth_m: f32, vine_wall_standoff_m: [f32; 2], vine_corner_margin_m: f32, vine_door_gap_m: f32, roof_edge_inset_m: f32, roof_tree_chance: f32 } // City overgrowth configuration loaded from `data/metro.json` `overgrowth`.
pub fn load_overgrowth(json: &str) -> Result<OvergrowthConfig, String> // Parses and validates the top-level `overgrowth` object from a `metro.json` string.
pub fn default_overgrowth() -> &'static OvergrowthConfig // Cached overgrowth settings loaded from `data/metro.json`.
pub fn overgrowth_props_in_chunk(metro: &MetroWorld, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32,) -> Vec<PropInstance> // Pure, deterministic overgrowth props whose XZ falls inside `chunk`.
pub fn overgrowth_props_in_chunk_with_config(metro: &MetroWorld, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32, cfg: &OvergrowthConfig, styles: &[StyleDef],) -> Vec<PropInstance> // Same as `overgrowth_props_in_chunk`, with explicit `OvergrowthConfig` and `StyleDef` slice.

world/src/metro/overgrowth_roofs.rs

world/src/metro/paint.rs
pub struct MetroLook { asphalt: [u8; 3], sidewalk: [u8; 3], lot_concrete: [u8; 3], lot_dirt: [u8; 3], sidewalk_width: f32, base_color: [u8; 3], wall_palette: Vec<[u8; 3]>, glass_color: [u8; 3], glass_dark: [u8; 3], broken_color: [u8; 3], roof_color: [u8; 3], far_color: [u8; 3], base_height: f32, bay_width: f32, max_bays_per_face: u32, pane_width_share: f32, pane_bottom_share: f32, pane_height_share: f32, pane_offset: f32, broken_one_in: u32, dark_one_in: u32, roof_box_height: f32, roof_box_share: f32, parapet_height: f32, step_height: f32, step_share: f32, rebuild_cell_m: f32, curb_height: f32, curb_width: f32, kerb_stone_length: f32, skyline_haze_share: f32 } // Placeholder colours and window grid numbers (`look` in data/metro.json). Colours are sRGB 0-255.
MetroLook::from_json(json: &str) -> Result<Self, String> // Reads the `look` key of a `metro.json` string. A missing key is an error.
MetroLook::load_from_file(path: impl AsRef<Path>) -> Result<Self, String> // Reads the `look` key from a `metro.json` file.
pub fn rgb(c: [u8 // sRGB bytes to a float colour (alpha 1).
pub fn metro_ground_color(base: Color, wx: f32, wz: f32, layout: &MetroLayout, look: &MetroLook) -> Color // Ground colour of New Halden at world point `(wx, wz)`.

world/src/metro/park.rs
pub const PARK_DATA: &str // Project path of the park layout.
pub const PARK_POND_MODEL: &str // The pond prop, placed at the pond centre as the first prop of the pond block.
pub struct ParkPond { x: f32, z: f32, radius_m: f32, reed_model: String, reed_count: usize, reed_ring_m: f32 } // The pond: a round water disc with a ring of reeds at its edge.
pub struct ParkPath { from: [f32; 2], to: [f32; 2] } // One old path, from `from` to `to` in park-local metres.
pub struct ParkProp { model: String, x: f32, z: f32, yaw: f32 } // One fixed prop of the park (fountain, bandstand, bench, lamp, ...).
pub struct ParkCrate { model: String, x: f32, z: f32, yaw: f32, table: String } // One loot container of the park (`table` is a `loot_tables.json` key).
pub struct ParkLayout { map_label: String, half_m: f32, pond: ParkPond, tree_models: Vec<String>, tree_count: usize, bush_models: Vec<String>, bush_count: usize, ground_models: Vec<String>, ground_count: usize, clear_radius_m: f32, paths: Vec<ParkPath>, path_slab_spacing_m: f32, path_yaw_jitter_rad: f32, path_missing_share: f32, path_broken_share: f32, path_broken_offset_m: f32, path_slab_model: String, path_cover_model: String, path_cover_share: f32, props: Vec<ParkProp>, crates: Vec<ParkCrate>, inner_street_density_share: f32, inner_street_lane_m: f32, inner_street_car_half_m: f32, inner_street_cars_per_strip: [usize; 2], inner_street_car_models: Vec<String>, inner_street_tuft_models: Vec<String>, inner_street_tuft_count: usize, inner_street_leaf_model: String, inner_street_leaf_count: usize } // The whole park layout as data (`data/park.json`).
ParkLayout::from_json(json: &str) -> Result<Self, String> // Parses and validates a `park.json` string.
pub fn default_park() -> &'static ParkLayout // Cached layout loaded from `data/park.json`.
pub struct ParkSite { centre: Vec2, yaw: f32, half: Vec2 } // Where the park sits: `centre` is its middle (world XZ), `yaw` the city yaw (radians),
pub fn park_site(layout: &MetroLayout) -> Option<ParkSite> // The park frame from the reserved `Park` blocks, or None when there are none.
pub fn park_contains(site: &ParkSite, p: Vec2) -> bool // True when world point `p` lies inside the park rect.
pub fn park_pond_world(metro: &MetroWorld) -> Option<Vec2> // The world centre of the pond (used by the flags, R45-06).
pub fn park_in_chunk(metro: &MetroWorld, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32,) -> PlaceChunk // Every park prop, pond reed, crate and scatter item whose centre falls in `chunk`, at

world/src/metro/park_scatter.rs
pub struct ScatterItem { model: String, local: Vec2, yaw: f32 } // One scattered model: park-local position and yaw relative to the city yaw.
pub fn park_scatter(metro: &MetroWorld, site: &ParkSite, layout: &ParkLayout) -> Vec<ScatterItem> // Every scatter item of the whole park, in a fixed order (the inner street strips last).

world/src/metro/park_strips.rs

world/src/metro/place.rs
pub struct MetroSite { key: String, name: String, center: Vec2, half_size: f32, yaw: f32, ground_y: f32 } // The placed city square. Local +Y points toward the camp; `yaw` is the Godot +Y rotation in radians.
MetroSite::to_local(&self, p: Vec2) -> Vec2 // World XZ point to site-local XZ (centre at the origin, local +Y toward camp).
MetroSite::to_world(&self, local: Vec2) -> Vec2 // Site-local XZ point back to world XZ.
MetroSite::signed_distance(&self, p: Vec2) -> f32 // Distance from `p` to the square: negative inside, positive outside.
MetroSite::corners(&self) -> [Vec2 // The four world-space corners of the square (counter-clockwise in local space).
MetroSite::contains_square(&self, p: Vec2) -> bool // True if world point `p` lies inside the square.
pub struct MetroPlacementFrame { reference_dir: Vec2, swamp_center_deg: f32, snow_center_deg: f32, towns: Vec<(Vec2, f32)>, river_chords: Vec<(Vec2, Vec2, f32)>, core_outer_radius: f32, spiral_step_m: f32, spiral_max_m: f32 } // Everything placement needs, extracted from the data files (or set by hand in tests).
pub fn place_metro(seed: u64, camp: Vec2, cfg: &MetroConfig) -> MetroSite // Places New Halden from the real data files (`data/world_layout.json`, `towns.json`, `rivers.json`).
pub fn place_metro_in_frame(seed: u64, camp: Vec2, cfg: &MetroConfig, frame: &MetroPlacementFrame,) -> MetroSite // Pure placement from an explicit frame: bearing from the swamp/snow seam, seeded jitter,
pub fn shortest_arc_midpoint_deg(a: f32, b: f32) -> f32 // Midpoint of the shorter arc between two bearings in degrees, normalised to `[0, 360)`.

world/src/metro/places.rs
pub const PLACE_KINDS: [(Reserved, &str, &str) // The three big places: reserved kind, `data/places/<key>.json` key, fallback loot table.
pub struct PlaceSite { kind: Reserved, main_lot: (i32, i32), yard_lots: [(i32, i32); 3], pos: Vec2, yaw: f32 } // One place: its main lot, its three yards and where the building stands.
PlaceSite::front(&self) -> Vec2 // Unit world XZ direction from the main building toward the avenue it faces.
PlaceSite::lot_centre(&self, layout: &MetroLayout, lot: (i32, i32)) -> Option<Vec2> // World XZ centre of one of the site's lots, or None when that block is absent.
pub enum LotRole { Main, Yard } // Which part of a place one block is (used by the ground paint). The vectors are site-local,
pub struct PlaceChunk { pois: Vec<PoiInstance>, props: Vec<PropInstance>, crates: Vec<LootSpot> } // Everything one chunk gets from the places (shared with the R42 army line).
pub fn place_info(reserved: Reserved) -> Option<(&'static str, &'static str)> // The data key and loot table of a place kind, or None for the other reserved kinds.
pub fn place_sites(layout: &MetroLayout) -> Vec<PlaceSite> // The three place sites of a layout, in `PLACE_KINDS` order.
pub fn place_site(layout: &MetroLayout, kind: Reserved) -> Option<PlaceSite> // The site of one place kind, or None when its 2x2 group is not all there.
pub fn lot_role(layout: &MetroLayout, block: &MetroBlock) -> Option<LotRole> // What part of a place `block` is, for the ground paint. None when it is not a place block.
pub fn places_in_chunk(metro: &MetroWorld, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32,) -> PlaceChunk // The POIs, props and crates of every place inside `chunk`, using the real data files.
pub fn places_in_chunk_with<'a>(metro: &MetroWorld, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32, data: &dyn Fn(Reserved) -> Option<&'a PlaceData>,) -> PlaceChunk // [`places_in_chunk`] with the place data supplied instead of read from `data/places/*.json`.

world/src/metro/places_data.rs
pub struct PlaceEntry { x: f32, y: f32, z: f32, yaw: f32, model: String, scale: f32, table: Option<String> } // One prop or crate in a place data file (`props`, `crates`, `yards.*`, `yardCrates.*`).
pub struct YardEntries { a: Vec<PlaceEntry>, b: Vec<PlaceEntry>, c: Vec<PlaceEntry> } // The three yard lots of a place, each in its own lot-local frame (`a`, `b`, `c`).
pub struct PlaceData { model: String, footprint: [f32; 2], floors: u32, crates: Vec<PlaceEntry>, props: Vec<PlaceEntry>, yards: YardEntries, yard_crates: YardEntries } // Shape of one `data/places/<kind>.json` file.
PlaceData::from_json(json: &str) -> Result<Self, String> // Parses and checks one place file.
PlaceData::load(path: impl AsRef<Path>) -> Result<Self, String> // Reads one place file.
PlaceData::all_entries(&self) -> impl Iterator<Item = &PlaceEntry> // Every entry of the file: crates, props and all yards, in file order.
PlaceData::all_yard_props(&self) -> impl Iterator<Item = &PlaceEntry> // Yard props of `a`, `b` and `c` in that order.
PlaceData::all_yard_crates(&self) -> impl Iterator<Item = &PlaceEntry> // Yard crates of `a`, `b` and `c` in that order.
pub fn place_data(kind: Reserved) -> Option<&'static PlaceData> // The place data of one reserved kind, or None when its file is missing or invalid.

world/src/metro/places_floor.rs
pub fn in_place_building(layout: &MetroLayout, p: Vec2) -> bool // True when `p` (world XZ) is inside the footprint of a hospital, police or fire station building.

world/src/metro/rooftops.rs
pub struct RoofLink { from_tower: usize, to_tower: usize, gap: f32, overlap: f32, plank_length: u32, plank_pos: Vec3, plank_yaw: f32, plank_y: f32, step_crate_from: Option<Vec3>, step_crate_to: Option<Vec3>, ladder: Option<ClimbLadder>, ladder_seg_count: usize } // One rooftop link (plank bridge + optional step crates and ladder) between two towers.
pub fn roof_links(metro: &MetroWorld) -> Vec<RoofLink> // Plans every rooftop link from climbable and fire-escape towers to nearby standing roofs.
pub fn rooftops_in_chunk(metro: &MetroWorld, chunk: (i32, i32)) -> ClimbChunk // Emits rooftop plank, step-crate and ladder props/ladders whose plank centre falls in `chunk`.

world/src/metro/rooftops/candidate.rs

world/src/metro/rooftops/geometry.rs

world/src/metro/safehouse.rs
pub struct SafeHouseLayout { shack: ShackLayout, ladder: LadderLayout, rooftop_camp: RooftopCampLayout } // The geometry blocks of `data/safe_house.json` (tower-local metres, R43 frame).
SafeHouseLayout::from_json(raw: &str) -> Result<Self, String>
pub struct ShackLayout { centre_local: [f32; 2], bed_local: [f32; 2], chest_local: [f32; 2], sign_local: [f32; 2], travel_point_local: [f32; 2] }
pub struct LadderLayout { foot_out_m: f32, deck_inset_m: f32, centre_x: f32, segment_m: f32 } // Rope ladder on the BACK face: foot on the street `foot_out_m` beyond it, deck inset on the roof.
pub struct RooftopCampLayout { map_label: String, props: Vec<PropSpec>, npcs: Vec<NpcSpec> }
pub struct PropSpec { model: String, local: [f32; 2], yaw: f32 } // A rooftop camp prop. `yaw` is relative to the tower.
pub struct NpcSpec { id: String, model: String, local: [f32; 2], yaw: f32, sitting: bool, role: Option<String> } // A rooftop camp NPC. `yaw` is relative to the tower.
pub fn safe_house_layout() -> Option<&'static SafeHouseLayout> // The one loader for `data/safe_house.json`. `None` (with a warning) when the file is bad.
pub fn safe_house_tower(metro: &MetroWorld) -> Option<usize> // The fire-escape tower nearest the city centre (ties: lowest index).
pub fn rooftop_camp_tower(metro: &MetroWorld) -> Option<usize> // The Core climb tower farthest from the safe house (no Core: any climb tower). Ties: lowest index.
pub struct SafeHouseSpots { tower: usize, deck_y: f32, shack: Vec3, bed: Vec3, chest: Vec3, sign: Vec3, travel_point: Vec3, ladder_foot: Vec3, ladder_deck: Vec3 } // World positions of everything on the safe house tower.
pub fn safe_house_spots(metro: &MetroWorld, layout: &SafeHouseLayout, height: &dyn Fn(f32, f32) -> f32,) -> Option<SafeHouseSpots>
pub fn safehouse_in_chunk(metro: &MetroWorld, layout: &SafeHouseLayout, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32, ladder_down: bool,) -> ClimbChunk // Props for the safe house chunk: shack, bed, chest, sign, plus the rope ladder
pub struct RooftopNpc { id: String, model: String, position: Vec3, yaw: f32, sitting: bool, role: String } // A rooftop camp NPC. `role` is "" when the layout gives none.
pub fn rooftop_camp_in_chunk(metro: &MetroWorld, layout: &SafeHouseLayout, chunk: (i32, i32),) -> (ClimbChunk, Vec<RooftopNpc>) // Rooftop camp props and NPCs on the camp tower's roof, only in its chunk.
pub struct ClimbRescueSeed { poi_id: String, building_id: String, position: Vec3, yaw: f32 } // A stop-floor survivor seed. The R44-04 pass turns it into a `RescueSpot`.
pub fn rescue_floor_seeds(metro: &MetroWorld) -> Vec<ClimbRescueSeed> // Picks `RESCUE_FLOOR_SEEDS` stop floors (not the top floor, not Camp), on different towers

world/src/metro/stadium.rs
pub const STADIUM_DATA: &str // Project path of the layout data.
pub const GATE_COUNT: usize // Gate points: north, east, south, west, in that order. // new: DECISIONS 2026-11-28
pub struct StadiumEntry { model: String, x: f32, z: f32, yaw: f32, len: f32 } // One placed model: stadium-local `x`/`z`, data `yaw` relative to the site, `len` (optional)
pub struct StadiumCrate { x: f32, z: f32, yaw: f32, model: String, table: String } // One loot container of the relief camp.
pub struct StadiumLayout { map_label: String, outer_half: [f32; 2], pitch_half: [f32; 2], apron_m: f32, stands: Vec<StadiumEntry>, floodlights: Vec<StadiumEntry>, gates: Vec<StadiumEntry>, pitch: StadiumEntry, goals: Vec<StadiumEntry>, relief_camp: Vec<StadiumEntry>, crates: Vec<StadiumCrate> } // The whole stadium layout as data (`data/stadium.json`).
StadiumLayout::from_json(json: &str) -> Result<Self, String> // Parses and checks a `stadium.json` string.
pub fn default_stadium() -> &'static StadiumLayout // Cached layout loaded from `data/stadium.json`.
pub struct StadiumSite { centre: Vec2, yaw: f32, gates: [Vec2; 4], pitch_half: Vec2, outer_half: Vec2 } // Where the stadium sits: `centre` is the group centre (world XZ), `yaw` the site yaw, `gates`
StadiumSite::to_world(&self, x: f32, z: f32) -> Vec2 // Stadium-local `(x, z)` to world XZ.
StadiumSite::to_local(&self, p: Vec2) -> Vec2 // World XZ to stadium-local `(x, z)`.
pub fn stadium_site(layout: &MetroLayout) -> Option<StadiumSite> // The stadium frame from the reserved 2x2 `Stadium` group. `None` when the group is not all
pub fn stadium_contains(site: &StadiumSite, p: Vec2) -> bool // True when `p` lies inside the outer oval (the stadium's walls).
pub fn stadium_clear_contains(site: &StadiumSite, apron_m: f32, p: Vec2) -> bool // True when `p` lies inside the outer oval grown by `apron_m` (the stadium and its plaza). Biome
pub fn in_stadium_clear(layout: &MetroLayout, p: Vec2) -> bool // True when world point `p` is in the stadium's clear area (outer oval plus apron). False when
pub fn stadium_in_chunk(metro: &MetroWorld, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32,) -> PlaceChunk // Every stadium prop and crate whose centre falls in `chunk`, at `height(x, z)`.

world/src/metro/state.rs
pub struct MetroWorld { config: MetroConfig, layout: MetroLayout, towers: Vec<TowerSpot>, highway: Highway, highway_field: HighwayHeightField, jam: Vec<JamProp>, look: MetroLook, towers_by_block: HashMap<(i32, i32), Vec<usize>>, damage: DamageSites, car_walls: OnceLock<Vec<(&'static str, f32, f32, f32)>>, wire_lines: OnceLock<Vec<crate::metro::life_wires::WireLinePlan>> } // Everything the metro city needs after the world is attached (built once per world).
pub fn index_towers_by_block(towers: &[TowerSpot]) -> HashMap<(i32, i32), Vec<usize>> // Groups tower indices by their block, for `MetroWorld::towers_by_block`.
MetroWorld::in_tower_footprint(&self, p: Vec2) -> bool // True when `p` is inside one of the standing tower footprints (squares rotated by each
MetroWorld::paint_ground(&self, color: Color, wx: f32, wz: f32) -> Color // Ground colour after the metro paint: city streets, sidewalks and lots, and the highway

world/src/metro/styles.rs
pub const VALID_SIZES: [u32 // Allowed square module widths in metres.
pub enum TowerStyle { Brick, Stone, Glass, Slab, Deco } // Architectural style of a New Halden tower.
TowerStyle::key(self) -> &'static str // Lowercase key used in model names and `--tower-style=`.
TowerStyle::parse(s: &str) -> Option<TowerStyle> // Parses a style key (`"brick"`, `"stone"`, `"glass"`, `"slab"`, `"deco"`).
pub struct StyleDef { key: TowerStyle, sizes: Vec<u32>, districts: Vec<MetroDistrict>, floors: [u32; 2], floor_height: f32, base_height: f32, crown_height: f32, roof_deck_height: f32, color: [u8; 3] } // Style definition loaded from `data/metro.json` `styles`.
pub fn load_styles(json: &str) -> Result<Vec<StyleDef>, String> // Parses and validates the `styles` array from a `metro.json` string.
pub fn validate_styles(styles: &[StyleDef]) -> Result<(), String> // Validates style sizes, floor ranges, district coverage and the landmark `deco` style.
pub fn default_styles() -> &'static [StyleDef] // Cached styles loaded from `data/metro.json`.
pub fn style_for(styles: &[StyleDef], key: TowerStyle) -> Option<&StyleDef> // Finds the `StyleDef` matching `key`.

world/src/metro/subway.rs
pub const TERRAIN_CELL_M: f32 // Terrain cell size in metres (same grid as `physics::CHUNK_CELL`).
pub struct SubwayStationDef { id: String, name: String, block: [i32; 2], yaw_deg: f32 }
pub struct SubwayDepths { hall_floor_m: f32, platform_floor_m: f32, hall_height_m: f32, platform_height_m: f32 }
pub struct SubwaySizes { hall_m: [f32; 2], platform_m: [f32; 2], stair_opening_m: [f32; 2], kiosk_m: [f32; 2], train_cars: u32, car_length_m: f32, car_width_m: f32, car_height_m: f32, door_gap_m: f32, door_height_m: f32 }
pub struct SubwayPlan { kiosk_centres_m: [[f32; 2]; 2], hall_centre_m: [f32; 2], platform_centre_m: [f32; 2] }
pub struct SubwayFlagPoses { kiosk_front_m: f32, hall_turnstile_m: f32, platform_stair_m: f32, train_door_m: f32, eye_height_m: f32 }
pub struct SubwayPillar { width_m: f32, height_m: f32 } // Solid box of each subway pillar (`data/subway.json` `pillar`).
pub struct SubwayLayout { map_label: String, stations: Vec<SubwayStationDef>, depths: SubwayDepths, sizes: SubwaySizes, plan: SubwayPlan, underground_below_m: f32, tunnel_rubble_height_m: f32, pillar: SubwayPillar, wall_thickness_m: f32, flag_poses: SubwayFlagPoses } // The whole of `data/subway.json`.
SubwayLayout::from_json(json: &str) -> Result<Self, String> // Parses and checks `subway.json` text.
pub fn default_subway() -> &'static SubwayLayout // Cached layout loaded from `data/subway.json` (via `paths::repo_path`).
pub struct SubwayShaft { kiosk: Vec2, yaw: f32, cut_min: Vec2, cut_max: Vec2 } // One street entrance: the kiosk, and its shaft cut in the terrain (world XZ, metres).
pub struct SubwayStation { id: String, name: String, centre: Vec2, yaw: f32, ground_y: f32, hall_floor_y: f32, platform_floor_y: f32, entrances: [Vec2; 2], shafts: Vec<SubwayShaft>, footprint_min: Vec2, footprint_max: Vec2, room_cuts: Vec<(Vec2, Vec2)>, hall_centre: Vec2, platform_centre: Vec2, train_car_centres: Vec<Vec2>, layout: SubwayLayout } // One built station. Positions are world XZ; heights are absolute world Y.
SubwayStation::to_world(&self, local: Vec2) -> Vec2 // Station frame point (metres, see the module doc) to world XZ.
pub fn subway_stations(layout: &MetroLayout) -> Vec<SubwayStation> // Every station of the city, built from the block grid and `data/subway.json`.
pub fn in_station_rooms(stations: &[SubwayStation], p: Vec2) -> bool // True when `p` (world XZ) is over an underground room of any station (hall, platform or strip).
pub fn station_contains_underground(st: &SubwayStation, p: glam::Vec3) -> bool // True when a world point is underground in a station: inside the footprint and more than
pub fn station_at(stations: &[SubwayStation], p: Vec2) -> Option<&SubwayStation> // The station whose footprint holds world XZ `p`, if any.

world/src/metro/subway_cut.rs
pub const CUT_CELLS: usize // Cells per chunk side (same as `physics::CHUNK_CELLS`). // new: DECISIONS 2026-11-28 (chunk grid)
pub fn cut_cells(stations: &[SubwayStation], coord: IVec2) -> Option<Vec<bool>> // The cut mask for chunk `coord` (`None` when no shaft touches it, which is most chunks).

world/src/metro/subway_loot.rs
pub const HALL_CRATES: usize // Crates per room (Decision 8, R46a).
pub const PLATFORM_CRATES: usize
pub const TRAIN_CRATES: usize
pub const HALL_CRATE_X_M: f32 // The two hall crates stand this far either side of the centre line, between the shaft walls.
pub const ROOM_SPOT_FRACTION: f32 // The two platform crates sit at a quarter of its length either side of the centre.
pub fn station_loot(st: &SubwayStation) -> Vec<LootSpot> // Every loot crate of one station, hall then platform then train.
pub fn facing_yaw(from: Vec2, to: Vec2) -> f32 // World yaw that faces from `from` toward `to` (forward = (-sin yaw, -cos yaw) in XZ).

world/src/metro/subway_props.rs
pub fn subway_props_in_chunk(stations: &[SubwayStation], coord: IVec2) -> Vec<PropInstance> // Every prop of every station that touches chunk `coord` (by its origin point).
pub fn on_station(stations: &[SubwayStation], p: Vec3) -> bool // True when a surface prop stands on a station footprint (kiosk, shaft or the station above).
WorldGenerator::subway_stations(&self) -> Vec<SubwayStation> // The station list for this world (empty when the city has no metro).
WorldGenerator::chunk_subway_holes(&self, coord: IVec2) -> Option<Vec<bool>> // The terrain cut mask for one chunk (see `subway_cut::cut_cells`).

world/src/metro/subway_walk.rs
pub const RAMP_MAX_DEG: f32 // Steepest ramp a walker can use (walk test). // new: DECISIONS 2026-11-28 (ramp slope limit)
pub fn station_colliders(st: &SubwayStation) -> Vec<Vec<[f32 // Every collider of one station, as convex world-space point sets (both platform ends closed).
pub fn station_colliders_open(st: &SubwayStation, open_ends: [bool // Every collider of one station. `open_ends` (index 0 = x0 end, 1 = x1 end) marks the platform
pub fn walk_path(st: &SubwayStation) -> Vec<Vec3> // The walk route from the street, down the kiosk shaft, through the ticket hall and the stair,
pub fn pillar_centres(st: &SubwayStation) -> Vec<Vec3> // Every pillar of one station, world XYZ with y on the floor: the two hall pillars first, then the
pub fn pillar_colliders(st: &SubwayStation) -> Vec<Vec<[f32 // One solid box per pillar (same order as `pillar_centres`): 8 world corners, a square footprint of
pub fn slope_deg(a: Vec3, b: Vec3) -> f32 // Slope of the step from `a` to `b` in degrees (0 when flat, 90 when vertical).

world/src/metro/subway_wall_solids.rs
pub const SEGMENT_HEIGHT_M: f32 // Height of the wall segment model. // new: DECISIONS 2026-11-29 (subway_wall_segment.glb)
pub struct WallFace { face: Vec3, inward: Vec2, depth_m: f32 } // One visible wall piece: the middle of its tile face at floor height, and the way into the room.
pub fn wall_faces(st: &SubwayStation, open: [bool // Every visible wall piece of one station. `open` marks the platform ends that open into a tunnel.
pub fn wall_colliders(st: &SubwayStation, open: [bool // One solid box (8 world points) per visible wall piece, its front exactly on the tile face.

world/src/metro/subway_zombies.rs
pub struct SubwayZombieGroup { id: String, position: Vec3, yaw: f32, spawn_offsets: Vec<Vec3> } // One sleeping group. `id` is the POI id in `data/poi.json`.
pub fn station_zombie_groups(st: &SubwayStation) -> Vec<SubwayZombieGroup> // The three groups of one station: hall, platform, train (train at the mean of its car centres).

world/src/metro/tower_parts.rs
pub enum PartKind { Base, Floor, Crown, Setback, LandmarkCrown, Interior } // Role of one modular piece in a tower stack.
pub enum DamageMode { Share, All } // How damaged `_floor_c` modules are selected for a tower. `All` is for the burnt block.
pub struct TowerPart { model: String, pos: Vec3, yaw: f32, kind: PartKind } // One placed modular kit piece of a tower in world space.
pub fn tower_parts(spot: &TowerSpot, style: &StyleDef, ground_y: f32, rng_seed: u64,) -> Vec<TowerPart> // Builds every stacked part (base, floors/setbacks, crown, lobby interior) for `spot`.
pub fn tower_parts_with_damage(spot: &TowerSpot, style: &StyleDef, ground_y: f32, rng_seed: u64, damage: DamageMode,) -> Vec<TowerPart> // Same as `tower_parts`, with explicit `DamageMode` (`All` is for the burnt block).
pub fn tower_parts_with_extras(spot: &TowerSpot, style: &StyleDef, ground_y: f32, rng_seed: u64, setbacks: &[SetbackSpec], lobby_props: &[LobbyProp], is_tallest_landmark: bool,) -> Vec<TowerPart> // Same as `tower_parts`, with explicit setbacks, lobby props and tallest-landmark flag.

world/src/metro/tower_parts/build.rs

world/src/metro/towers.rs
pub enum TowerKind { Lowrise, Midrise, Highrise, Landmark } // Kind of a tower spot: its district decides the kind, landmarks are their own kind.
pub struct TowerSpot { pos: Vec2, half: Vec2, yaw: f32, height: f32, floors: u32, kind: TowerKind, landmark: bool, block: (i32, i32), style: TowerStyle, size: u32 } // One tower lot: a snapped square footprint with a style, floor count and height.
pub fn plan_towers(layout: &MetroLayout, cfg: &MetroConfig) -> Vec<TowerSpot> // Plans every tower of the city using `data/metro.json` styles. Same site, same vector.
pub fn plan_towers_with_styles(layout: &MetroLayout, cfg: &MetroConfig, styles: &[StyleDef],) -> Vec<TowerSpot> // Plans every tower of the city using an explicit slice of style definitions.

world/src/metro/traces.rs
pub fn traces_props_in_chunk(metro: &MetroWorld, chunk: (i32, i32), height: &dyn Fn(f32, f32) -> f32,) -> Vec<PropInstance> // Emits every survivor-trace prop (`car_wall_stack`, graffiti, posters, rooftop camps, sidewalk

world/src/metro/traces_camps.rs
pub struct CampSite { pos: Vec3, yaw: f32, tower: usize } // One placed rooftop survivor camp (`--metro=camp` reads this).
pub fn camp_sites(metro: &MetroWorld) -> Vec<CampSite> // Lists every rooftop camp across New Halden using the city's ground height.
pub fn lobby_dressing(_spot: &TowerSpot, cfg: &TraceConfig, seed: u64) -> Vec<LobbyProp> // Rolls `lobbyDressing` entries for one tower's ground-floor lobby (not used by `tower_parts`;

world/src/metro/traces_config.rs
pub struct CarWallsConfig { count: [usize; 2], min_district: String, in_m: [f32; 2] } // Settings for street-end car barricades (`traces.carWalls`).
pub struct LobbyDressingEntry { model: String, chance: f32, y: f32, x: f32, z: f32, yaw: f32 } // One candidate interior dressing piece for a tower lobby (`traces.lobbyDressing`).
pub struct TraceConfig { car_walls: CarWallsConfig, wall_width_m: f32, gap_m: f32, wall_offset_m: f32, graffiti_lobby_chance: f32, graffiti_street_wall_chance: f32, graffiti_height_m: [f32; 2], poster_chance: f32, poster_height_m: [f32; 2], poster_x_share: [f32; 2], camp_chance: f32, camp_floors: [u32; 2], camp_size_m: f32, camp_margin_m: f32, body_sidewalk_chance: f32, lobby_ceiling_y: f32, lobby_dressing: Vec<LobbyDressingEntry> } // Survivor trace settings (`traces` in `data/metro.json`).
TraceConfig::validate(&self) -> Result<(), String> // Checks all chances, ranges and lobby bounds.
pub fn load_traces(json: &str) -> Result<TraceConfig, String> // Parses and validates the top-level `traces` object from a `metro.json` string.
pub fn default_traces() -> &'static TraceConfig // Cached `TraceConfig` loaded from `data/metro.json` (uses `TraceConfig::default()` if the

world/src/metro/traces_walls.rs
pub fn car_wall_sites(metro: &MetroWorld) -> Vec<(Vec2, f32)> // Lists `(world_xz, yaw)` of every planned street-end car barricade in New Halden.

world/src/metro/tunnel.rs
pub struct TunnelPair { id: String, from: String, to: String }
pub struct TunnelCrateCounts { service: u32, wreck: u32 }
pub struct TunnelLayout { bore_width_m: f32, bore_height_m: f32, piece_length_m: f32, mouth_lead_m: f32, walkway_width_m: f32, walkway_raise_m: f32, rail_gauge_m: f32, wreck_length_m: f32, wreck_width_m: f32, wreck_tilt_deg: f32, gap_m: f32, wreck_clear_m: f32, wreck_fraction: f32, door_fraction: f32, door_width_m: f32, door_height_m: f32, room_length_m: f32, room_depth_m: f32, room_height_m: f32, zombie_fractions: Vec<f32>, signal_every_m: f32, puddle_count: u32, crate_counts: TunnelCrateCounts, tunnel_walk_limit_s: f32, max_bend_deg: f32, curve_samples: usize, pairs: Vec<TunnelPair> } // The `tunnels` block of `data/subway.json`.
TunnelLayout::from_json(json: &str) -> Result<Self, String> // Parses and checks the `tunnels` block (the whole `subway.json` text is passed in).
pub fn default_tunnels() -> &'static TunnelLayout // Cached tunnel block from `data/subway.json` (via `paths::repo_path`).
pub struct TunnelWreck { centre: Vec3, yaw: f32, length_m: f32, tilt_deg: f32, gap_m: f32 } // The derailed car across the bore. `centre` is on the centreline at the wreck's path fraction.
pub struct TunnelDoor { at: Vec3, yaw: f32 } // The service door on the far wall. `at` is the floor point at the centre of the opening.
pub struct SubwayTunnel { id: String, from: String, to: String, centreline: Vec<Vec3>, bore_width_m: f32, bore_height_m: f32, walkway_side_z: f32, doors: Vec<TunnelDoor>, wreck: TunnelWreck, room_centre: Vec3, street_y: f32, data: TunnelLayout, subway: SubwayLayout } // One built tunnel. Positions are world XYZ; `centreline[0].y` is the floor.
pub fn subway_tunnels(stations: &[SubwayStation]) -> Vec<SubwayTunnel> // Every tunnel of the city, from the data pairs. A pair whose station is missing is skipped.
pub fn point_at_fraction(t: &SubwayTunnel, f: f32) -> Vec3 // Arc-length position (metres from the start mouth) of the floor point at `f` of the path.
pub fn tunnel_length_m(t: &SubwayTunnel) -> f32 // Total length of the centreline in metres.
pub fn piece_count(t: &SubwayTunnel) -> usize // Number of 16 m pieces (the last one may be shorter).
pub fn piece_span(t: &SubwayTunnel, k: usize) -> (f32, f32) // Arc-length span `[start, end]` of piece `k` (metres from the start mouth).
pub fn tunnel_contains_underground(t: &SubwayTunnel, p: Vec3) -> bool // True when a world point is underground in a tunnel: inside the bore or the service room, and more
pub fn tunnel_at(tunnels: &[SubwayTunnel], p: Vec3) -> Option<&SubwayTunnel> // The tunnel whose bore holds world point `p` (floor to just above the ceiling), if any.

world/src/metro/tunnel_loot.rs
pub const SERVICE_TABLE: &str // Loot table of the service room crates (`data/loot_tables.json`).
pub const WRECK_TABLE: &str // Loot table of the wreck crates (`data/loot_tables.json`).
pub fn tunnel_loot(t: &SubwayTunnel) -> Vec<LootSpot> // Every loot crate of one tunnel: service room first, then the wreck.

world/src/metro/tunnel_path.rs
pub struct Run { s0: f32, len: f32, p0: Vec2, dir: Vec2, lat: Vec2 } // One straight run of the centreline: its arc-length start, length and frame in world XZ.
pub fn runs(centreline: &[Vec3]) -> Vec<Run> // The straight runs of a centreline (consecutive points), with arc-length starts.
pub fn total_len(runs: &[Run]) -> f32 // Total arc length of the runs in metres.
pub fn world(runs: &[Run], s: f32, lat: f32, y: f32) -> Vec3 // World point at arc length `s`, lateral `lat` and height `y` (absolute).
pub fn open_ends_for(st: &SubwayStation, stations: &[SubwayStation]) -> [bool // Which platform ends of `st` open into a tunnel (index 0 = x0 end, 1 = x1 end): the end nearest

world/src/metro/tunnel_props.rs
pub fn tunnel_props_in_chunk(tunnels: &[SubwayTunnel], coord: IVec2) -> Vec<PropInstance> // Every tunnel prop whose position lies in chunk `coord` (the chunk of its position, as the station props).
pub fn tunnel_pieces(t: &SubwayTunnel) -> Vec<(&'static str, Vec3, f32)> // Every prop of tunnel `t`, as (model name, world position, yaw). Positions are on the floor.

world/src/metro/tunnel_walk.rs
pub fn piece_colliders(t: &SubwayTunnel, k: usize) -> Vec<Vec<[f32 // Colliders of piece `k` of the bore (`piece_span`). Each set lies inside the piece's span.
pub fn bore_colliders(t: &SubwayTunnel) -> Vec<Vec<[f32 // Colliders of the bore, all pieces in order.
pub fn room_colliders(t: &SubwayTunnel) -> Vec<Vec<[f32 // The service room behind the far-wall door: floor, ceiling, outer wall, two side walls. The
pub fn wreck_body_lateral(t: &SubwayTunnel) -> f32 // Lateral position of the wreck body's centre. The body sits on the walkway side so that its
pub fn wreck_colliders(t: &SubwayTunnel) -> Vec<Vec<[f32 // The derailed car, as three tilted boxes (cab end, body, crushed end). The body sits at
pub fn tunnel_colliders(t: &SubwayTunnel) -> Vec<Vec<[f32 // Every collider of the tunnel: the bore pieces, the room and the wreck.
pub fn walkway_clear_m(t: &SubwayTunnel) -> f32 // Clear width on the walkway side at the wreck: from the wreck's walkway-side edge (highest
pub fn tunnel_walk_path(t: &SubwayTunnel) -> Vec<Vec3> // The walk route from mouth A to mouth B: the centreline, except around the wreck. There the route

world/src/metro/tunnel_zombies.rs
pub fn tunnel_zombie_groups(t: &SubwayTunnel) -> Vec<SubwayZombieGroup> // The sleeping groups of one tunnel, in `zombieFractions` order.

world/src/mine/bake.rs
pub fn encode(intensity: f32, baked_max: f32) -> u8 // Alpha byte of an intensity (sqrt encoded, clamped to 0..bakedMax).
pub fn decode(alpha: u8, baked_max: f32) -> f32 // Intensity of an alpha byte: `bakedMax * (a / 255)^2`, the inverse of `encode`.
pub fn shadow(cfg: &LampConfig, shape: &CarvedShape, from: Vec3, to: Vec3) -> f32 // Soft shadow from `from` toward the lamp at `to`: 0 when the march meets rock, 1 when clear.
pub fn intensity(cfg: &LampConfig, shape: &CarvedShape, lamps: &[Vec3], p: Vec3, n: Vec3) -> f32 // Light intensity at the cave point `p` (mine-local) with air-facing normal `n`, from `lamps`.
pub fn apply(cfg: &MineConfig, seed: i32, bounds: (Vec3, Vec3), positions: &[Vec3], normals: &[Vec3], colors: &mut [[u8 // Writes the baked light into the alpha of every vertex colour of one block (RGB is left alone).

world/src/mine/config.rs
pub struct MineConfig { voxel_m: f32, collider_voxel_m: f32, block_m: f32, rock_noise: RockNoise, blend: f32, round_fraction: f32, nodes: Vec<NodeDef>, tunnels: Vec<TunnelDef>, ore_spots: Vec<OreSpotDef>, ore_tries: u32, colors: ColorsDef, site: SiteConfig, lamps: LampConfig, dress: super::dress::DressConfig } // The whole mine: voxel sizes, rock noise, blending, the layout graph, ore spots and colours.
pub struct SiteConfig { search_centre: [f32; 2], search_radius_m: f32, step_m: f32, yaw_steps: u32, min_cover_m: f32, exempt_near_mouth_m: f32, pad_half_m: [f32; 2], pad_blend_m: f32, pad_border_m: f32, portal_cut_m: f32, prop_clear_m: f32, face_depth_m: f32, face_rise_m: f32, hill_depth_m: f32, hill_rise_m: f32, pad_max_slope_m: f32, rise_step_m: f32, clear_m: f32, hole_margin_m: f32, trim_sink_m: f32, ground_piece_m: f32, biome: String } // Where the mine goes in the world (the `site` block of data/mine.json).
pub struct RockNoise { amplitude_m: f32, frequency: f32, octaves: i32, floor_amplitude_scale: f32, floor_band_m: f32 }
pub enum NodeKind { Hall, Room, Cavern, Junction }
pub struct NodeDef { id: String, pos: [f32; 3], kind: NodeKind, size: [f32; 3] }
pub enum TunnelStyle { Drift, Cave, Ramp }
pub struct TunnelDef { from: String, to: String, width: f32, height: f32, style: TunnelStyle }
pub enum Ore { Coal, Copper, Iron, Silver, Quartz, Gold, Gem }
pub struct OreSpotDef { node: String, ore: Ore, count: u32 }
pub struct BandDef { from_depth_m: f32, rgb: [u8; 3] }
pub struct ColorsDef { bands: Vec<BandDef>, ore_rgb: BTreeMap<Ore, [u8; 3]>, ao_strength: f32, ao_steps: Vec<f32>, ao_weights: Vec<f32>, noise_variation: f32, floor_darken: f32, floor_up_dot: f32, ore_tint: f32, ore_radius_m: f32, pad_rgb: [u8; 3], pad_noise: f32 }
MineConfig::from_json(text: &str) -> Result<Self, String> // Parses the config from JSON text and checks that every id it names exists.
MineConfig::load() -> Result<Self, String> // Loads `data/mine.json` from the repo.

world/src/mine/dress.rs
pub const PORTAL: &str
pub const SUPPORT: &str
pub const SUPPORT_OLD: &str
pub const RAIL: &str
pub const CART: &str
pub const CART_ORE: &str
pub const LAMP: &str
pub const CABLE: &str
pub const LADDER: &str
pub struct DressConfig { portal_x_m: f32, support_spacing_m: f32, support_end_clear_m: f32, old_below_m: f32, old_every: usize, old_chance: f32, rail_piece_m: f32, rail_top_m: f32, rail_node: String, rail_join_gap_m: f32, carts_per_drift: usize, cable_piece_m: f32, cable_hook_m: f32, lamp_bulb_up_m: f32, lamp_bulb_front_m: f32, clear_path_m: f32, grid_step_m: f32, inset_m: f32, air_margin_m: f32, wall_near_m: f32, ladder_nodes: Vec<String>, ladder_gap_m: f32, solid_box: Vec<String>, clutter: Vec<ClutterRule>, detail: DetailConfig, hall: super::dress_hall::HallConfig } // The `dress` block of data/mine.json.
pub struct ClutterRule { model: String, radius_m: f32, node: String, count: usize, nearest: bool } // One clutter rule: `count` pieces of `model` (footprint `radius_m`) in the node `node`. `nearest`
pub struct MineProp { model: String, local: Vec3, front: Vec2, part: usize } // One placed piece of kit: its model, its origin on the floor (mine-local), the horizontal
pub fn dress(cfg: &MineConfig, seed: i32) -> Vec<MineProp> // The kit of the whole mine, in a fixed order (portal, tunnels, halls, clutter, ladders, detail).
pub fn tunnel_front(a: Vec3, b: Vec3) -> Vec2 // Horizontal unit direction of a tunnel from its first end to its second (local x, z).

world/src/mine/dress_clutter.rs
pub struct Floor { shape: CarvedShape, margin: f32 } // The carved shape of the whole mine, asked for floors and air.
Floor::new(cfg: &MineConfig, seed: i32) -> Self
Floor::distance(&self, p: Vec3) -> f32 // Carved distance at `p` (negative in air, positive in rock).
Floor::is_air(&self, p: Vec3) -> bool // True when `p` is air with the margin to spare.
Floor::floor_y(&self, x: f32, z: f32, start_y: f32, depth_m: f32) -> Option<f32> // The floor under (x, z): marches down from `start_y` (which must be air) for `depth_m` and
Floor::floor_y_step(&self, x: f32, z: f32, start_y: f32, depth_m: f32, step: f32) -> Option<f32> // `floor_y` with a chosen march step (the detail pass uses a coarser one: it asks many times).
Floor::ceiling_y(&self, x: f32, z: f32, start_y: f32, height_m: f32, step: f32) -> Option<f32> // The ceiling over (x, z): marches up from `start_y` (which must be air) for at most
pub fn clutter(cfg: &MineConfig, floor: &Floor, rng: &mut DotnetRandom, out: &mut Vec<MineProp>) // The clutter of every rule: each piece goes at a free spot inside its node.
pub fn ladders(cfg: &MineConfig, floor: &Floor, rng: &mut DotnetRandom, out: &mut Vec<MineProp>) // One ladder per node in `ladderNodes`: it stands on the floor against the first wall found from

world/src/mine/dress_detail.rs
pub const STALACTITES: &str
pub const LAGGING: &str
pub const VENT_PIPE: &str
pub const CHAIN: &str
pub const BUCKET: &str
pub const LANTERN: &str
pub const ROCKS: &str
pub const PUDDLE: &str
pub const BRACE: &str
pub struct DetailConfig { stalactite_spacing_m: f32, stalactite_chance: f32, lagging_spacing_m: f32, lagging_chance: f32, lagging_radius_m: f32, vent_piece_m: f32, vent_drop_m: f32, chain_spacing_m: f32, chain_chance: f32, bucket_every: usize, bucket_side_m: f32, bucket_radius_m: f32, lantern_count: usize, lantern_radius_m: f32, rocks_spacing_m: f32, rocks_chance: f32, rocks_radius_m: f32, rocks_per_ore: usize, puddle_count: usize, puddle_radius_m: f32, puddle_step_m: f32, brace_every: usize, brace_offset_m: f32, brace_radius_m: f32 } // The `detail` block of data/mine.json `dress`: how dense each detail kind is and the footprint
pub fn detail(cfg: &MineConfig, floor: &Floor, seed: i32, rng: &mut DotnetRandom, out: &mut Vec<MineProp>) // Places every detail prop of the mine on top of the kit already in `out`.

world/src/mine/dress_hall.rs
pub struct HallConfig { grid_step_m: f32, footprint_lift_m: f32, wall_frac: f32, max_bury_m: f32, max_float_m: f32, piece_gap_m: f32, rail_gap_m: f32, chute_rail_max_m: f32, near_max_m: f32, walkway_gap_m: f32, stairs_gap_m: f32, stairs_back_m: f32, stairs_front_m: f32, radius_m: BTreeMap<String, f32>, size_m: BTreeMap<String, PlanSize>, segments: BTreeMap<String, SegmentAxis>, existing_radius_m: BTreeMap<String, f32>, plans: Vec<HallPlan> } // The `hall` block of data/mine.json `dress`: the set pieces of the halls and caverns.
pub struct PlanSize { width_m: f32, depth_m: f32 } // The plan size of one model: `width` along its X axis, `depth` along its front (Y).
pub enum SegmentAxis { Side, Front } // The axis a long model's footprint runs along.
pub struct HallPlan { node: String, run: Option<RunPlan>, wall: Vec<String>, near: Vec<[String; 2]>, rail: Vec<String> } // What one node gets, in placement order (run, wall, near pairs, rail).
pub struct RunPlan { walkway: String, stairs: String, walkway_count: usize, stairs_count: usize } // A walkway run along one wall, with stairs at its far end.
pub fn hall(cfg: &MineConfig, floor: &Floor, out: &mut Vec<MineProp>) // Places the hall set pieces after the rest of the kit is in `out`.

world/src/mine/lamps.rs
pub struct LampConfig { spacing_m: f32, ceiling_m: f32, per_hall: usize, hall_frac: f32, hall_ring_up_frac: f32, hall_spacing_m: f32, hall_row_frac: f32, hall_drop_m: f32, rgb: [f32; 3], range_m: f32, energy: f32, angle_deg: f32, baked_max: f32, shadow_steps: usize, soft_k: f32, bias_m: f32, step_min_m: f32, step_max_m: f32 } // The `lamps` block of data/mine.json: placement, colour and energy, and the baked cave light.
pub fn tunnel_lamps(cfg: &MineConfig, tunnel: usize) -> Vec<Vec3> // Mine-local lamp positions along one tunnel: the first lamp half a spacing in, then one every
pub fn hall_lamps_for(cfg: &MineConfig, node: usize) -> Vec<Vec3> // Mine-local lamp positions of one hall or cavern (empty for the other node kinds): a ring near
pub fn hall_lamps(cfg: &MineConfig) -> Vec<Vec3> // Mine-local lamp positions on the wall ring and the ceiling row of every hall and cavern.
pub fn local_lamps(cfg: &MineConfig) -> Vec<Vec3> // Every lamp of the mine in mine-local metres, in a fixed order (tunnels, then halls).

world/src/mine/layout.rs
pub fn node_index(cfg: &MineConfig, id: &str) -> Option<usize> // Index of the node with this id.
pub fn part_count(cfg: &MineConfig) -> usize // Number of parts (nodes + tunnels).
pub fn tunnel_nodes(cfg: &MineConfig, tunnel: usize) -> (usize, usize) // The two node indices a tunnel joins.
pub fn tunnel_ends(cfg: &MineConfig, tunnel: usize) -> (Vec3, Vec3) // Start and end point of a tunnel (its node centres).
pub fn tunnel_length(cfg: &MineConfig, tunnel: usize) -> f32 // Length of one tunnel in metres.
pub fn part_bounds(cfg: &MineConfig, part: usize) -> (Vec3, Vec3) // Axis-aligned bounds (min, max) of one part, in metres.
pub fn all_bounds(cfg: &MineConfig) -> (Vec3, Vec3) // Bounds (min, max) of the whole mine.
pub fn parts_touching(cfg: &MineConfig, min: Vec3, max: Vec3, margin: f32) -> Vec<usize> // Parts whose bounds overlap the box (min, max) grown by `margin` metres.
pub fn neighbours(cfg: &MineConfig, part: usize) -> Vec<usize> // Parts joined to this part: a node's tunnels, or a tunnel's two nodes.
pub fn reachable_from(cfg: &MineConfig, start: &str) -> Vec<bool> // Per part: can it be reached from the node `start` by walking through parts?
pub fn passage_length(cfg: &MineConfig) -> f32 // Total length of all tunnels in metres.
pub fn part_name(cfg: &MineConfig, part: usize) -> String // Name of a part: the node id, or "from-to" for a tunnel.
pub fn part_index(cfg: &MineConfig, name: &str) -> Option<usize> // The part with this name (see `part_name`), None when there is no such part.
pub fn hops_from(cfg: &MineConfig, start: usize) -> Vec<usize> // Graph steps from `start` to every part (`usize::MAX` for parts that cannot be reached).
pub fn part_at(cfg: &MineConfig, seed: i32, local: Vec3) -> Option<usize> // The part whose own carved shape holds the mine-local point most deeply (most negative distance),

world/src/mine/mesh.rs
pub struct MineBlockMesh { positions: Vec<Vec3>, indices: Vec<u32>, colors: Vec<[u8; 4]>, bounds: (Vec3, Vec3), parts: Vec<usize> } // One render block: triangles (facing the air), vertex colours and the parts it touches.
pub struct MineColliderMesh { positions: Vec<Vec3>, indices: Vec<u32> } // One collider block: positions and triangles only.
pub fn build_block(cfg: &MineConfig, seed: i32, ground: &Ground, block: IVec3, voxel_m: f32) -> MineBlockMesh // Full render mesh of one block (positions, triangles, colours) at `voxel_m`.
pub fn build_collider_block(cfg: &MineConfig, seed: i32, ground: &Ground, block: IVec3) -> MineColliderMesh // Collider mesh of one block (same shape at `colliderVoxelM`, no colours).
pub fn blocks_near_mine(cfg: &MineConfig) -> Vec<IVec3> // Blocks (cubes of `blockM`) that touch the carved space. Empty blocks are not listed.

world/src/mine/mod.rs
pub struct MineLayout<'a> { cfg: &'a MineConfig, seed: i32 } // The mine layout through the generic inside-world interface (V10 W3): the mine is entry #1 of
MineLayout<'a>::new(cfg: &'a MineConfig, seed: i32) -> Self
pub fn merge_cut_masks(a: Option<Vec<bool>>, b: Option<Vec<bool>>) -> Option<Vec<bool>> // Union of two ground cut masks (32 x 32 cells each, None = no cut). None when neither cuts.
pub fn ore_spot_positions(cfg: &MineConfig, seed: i32) -> Vec<(Ore, glam::Vec3)> // Points on the rock surface of the named nodes, one list entry per ore spot in `data/mine.json`.

world/src/mine/sdf.rs
pub struct Sample { d: f32, floor_h: f32 } // Distance and walking-floor height of one sample point.
pub struct CarvedShape { shapes: Vec<Shape>, ids: Vec<usize>, noise: FastNoiseLite, blend: f32, noise_amp: f32, floor_scale: f32, floor_band: f32 } // The carved space of the mine, for all parts or only those near a box.
CarvedShape::new(cfg: &MineConfig, seed: i32) -> Self // The whole mine.
CarvedShape::single(cfg: &MineConfig, seed: i32, part: usize) -> Self // One part alone (its own shape and rock noise), for "which part is this point in".
CarvedShape::near(cfg: &MineConfig, seed: i32, min: Vec3, max: Vec3, margin: f32) -> Self // Only the parts whose bounds overlap (min, max) grown by `margin`.
CarvedShape::part_ids(&self) -> &[usize] // Original part numbers used by this shape.
CarvedShape::sample(&self, p: Vec3) -> Sample // Signed distance and floor height at `p`.
CarvedShape::distance(&self, p: Vec3) -> f32 // Signed distance at `p` (see `sample`).
CarvedShape::carved_distance(&self, p: Vec3) -> f32 // Carved distance at `p` without the rock noise (cheap; the light bake marches through it).
CarvedShape::noise_at(&self, p: Vec3) -> f32 // Raw rock noise at `p`, in about -1..1 (used for colour variation).

world/src/mine/shade.rs
pub fn vertex_colors(cfg: &MineConfig, shape: &CarvedShape, positions: &[Vec3], normals: &[Vec3], ores: &[(Ore, Vec3)],) -> Vec<[u8 // Colours (RGBA) for each vertex. `normals` point into the rock (SDF gradient).

world/src/mine/site.rs
pub struct MineSite { origin: Vec3, yaw: f32 } // Placement of the mine: the mouth's world position (y = ground height there) and the yaw.
MineSite::to_world(&self, local: Vec3) -> Vec3 // Mine-local metres to world. Yaw turns the local frame; forward is `(-sin yaw, -cos yaw)`
MineSite::to_local(&self, world: Vec3) -> Vec3 // World metres to mine-local (the inverse of `to_world`).
MineSite::world_xz_bounds(&self, cfg: &MineConfig) -> (Vec2, Vec2) // Axis-aligned world bounds (x, z) of the whole mine, without any margin.
pub struct MinePlacement { cfg: MineConfig, site: MineSite } // The placed mine: its layout data and where it stands. Stored once on the world generator.
MinePlacement::flatten(&self, x: f32, z: f32, natural: f32) -> f32 // Ground height after the mouth pad: flat at the mouth height inside the pad, blended back
MinePlacement::clears_props(&self, x: f32, z: f32) -> bool // True where scattered props (trees, rocks) must not stand: the pad grown by `propClearM`.
MinePlacement::pad_border_contains(&self, x: f32, z: f32) -> bool // True inside the pad and its packed-dirt border (painted on the ground, MINE-2C).
pub fn pad_height(natural: f32, local_x: f32, local_z: f32, mouth_y: f32, cfg: &MineConfig) -> f32 // Height at mine-local (x, z) after the pad: `mouth_y` inside the pad rectangle (centre half a
pub fn pad_rect(cfg: &MineConfig, grow: f32) -> (Vec2, Vec2) // The flat pad as a mine-local rectangle (centre, half sizes): from `portalCutM` into the hill to
pub struct SiteInputs<'a> { natural: &'a dyn Fn(f32, f32) -> f32, is_mountain: &'a dyn Fn(f32, f32) -> bool, is_blocked: &'a dyn Fn(f32, f32) -> bool, centre: Vec2 } // Terrain answers the search needs, in world metres.
pub struct SiteSearch { site: MineSite, fallback: bool, score: f32 } // The chosen site. `fallback` is true when no candidate met every rule (the best one is used).
pub fn find_site(cfg: &MineConfig, seed: i32, inp: &SiteInputs) -> SiteSearch // Finds the mouth. Candidates are mountain-biome grid points, nearest first, each tried with every
pub fn cover_margins(cfg: &MineConfig, shape: &CarvedShape, blocks: &[IVec3], site: &MineSite, natural: &dyn Fn(f32, f32) -> f32, mut visit: impl FnMut(Vec2, f32) -> bool,) // Cover rule, for each block column of the mine: calls `visit(local_xz, margin)` where margin is

world/src/mine/site_hill.rs
pub fn face_rise(cfg: &MineConfig, site: &MineSite, inp: &SiteInputs) -> f32 // How steep the face in front of the mouth is: the natural rise at `faceDepthM` into the hill.
pub fn hill_face(cfg: &MineConfig, site: &MineSite, inp: &SiteInputs) -> Option<f32> // The face rise when the site passes the hillside rule, else None. The face must rise
pub fn pad_border_contains(cfg: &MineConfig, site: &MineSite, wx: f32, wz: f32) -> bool // True inside the pad and its packed-dirt border (the pad rectangle grown by `padBorderM`).

world/src/mine/surface.rs
pub struct Ground<'a> { site: &'a MineSite, height: &'a dyn Fn(f32, f32) -> f32, cell_m: f32 } // The ground the cave is cut against: the final ground height in world metres (`height(x, z)`),
Ground<'_>::touches(&self, min: Vec3, max: Vec3) -> bool // True when the ground is between the box's lowest and highest world y somewhere over the box
Ground<'_>::is_piece(&self, cfg: &MineConfig, local: Vec3, grad: Vec3) -> bool // True for a vertex that is part of the ground piece of a cut block: it sits on the ground
pub fn cell_is_cut(shape: &CarvedShape, ground: &Ground, min: Vec2) -> bool // Ground cut rule, shared by the chunk hole mask and the cave's keep rule. The cell whose min
pub fn trim_above_ground(mesh: &mut MineBlockMesh, cfg: &MineConfig, seed: i32, ground: &Ground) // Keeps a cave triangle when its centroid lies in a cut cell, or under the ground by `trimSinkM`.
pub fn world_blocks(cfg: &MineConfig, seed: i32, ground: &Ground) -> Vec<MineBlockMesh> // Every cave block that has a surface, as world-space meshes: built, trimmed by `trim_above_ground`,

world/src/noise.rs
pub struct GodotNoise { noise: FastNoiseLite } // A wrapper around `FastNoiseLite` configured with Godot 4 defaults:
GodotNoise::new() -> Self
GodotNoise::with_seed(seed: i32) -> Self
GodotNoise::simplex(seed: i32, frequency: f32) -> Self
GodotNoise::fbm(seed: i32, frequency: f32, octaves: i32) -> Self
GodotNoise::set_seed(&mut self, seed: i32)
GodotNoise::set_frequency(&mut self, frequency: f32)
GodotNoise::set_noise_type(&mut self, noise_type: NoiseType)
GodotNoise::set_fractal_type(&mut self, fractal_type: FractalType)
GodotNoise::set_fractal_octaves(&mut self, octaves: i32)
GodotNoise::set_fractal_lacunarity(&mut self, lacunarity: f32)
GodotNoise::set_fractal_gain(&mut self, gain: f32)
GodotNoise::set_fractal_weighted_strength(&mut self, weighted_strength: f32)
GodotNoise::get_noise_2d(&self, x: f32, y: f32) -> f32

world/src/poi.rs
pub struct PoiInstance { id: String, building_id: String, position: Vec3, yaw: f32, loot_table: Option<String> } // One building placed in a chunk.
PoiInstance::new(id: impl Into<String>, building_id: impl Into<String>, position: Vec3, yaw: f32) -> Self
PoiInstance::with_loot_table(mut self, loot_table: impl Into<String>) -> Self
pub struct PoiBuildingDef { id: String, lot: [f32; 2], biome: HashMap<String, f32>, chance_per_chunk: f32, min_flatness: f32, min_distance_from_spawn: f32, loot_table: String, zombies: [i32; 2], zombie_models: Vec<String>, wake_height_m: f32, ignore_poi_cap: bool } // One building type's rules, from data/poi.json.
PoiBuildingDef::half_width(&self) -> f32
PoiBuildingDef::half_depth(&self) -> f32
PoiBuildingDef::reach(&self) -> f32
pub struct PoiConfigData { lot_margin: f32, max_sink: f32, approach_distance: f32, max_active_zombies: i32, buildings: Vec<PoiBuildingDef> } // Shape of data/poi.json.
PoiConfigData::get(&self, building_id: &str) -> Option<&PoiBuildingDef>
pub struct PoiConfig
PoiConfig::load_from_file(path: impl AsRef<Path>) -> Result<PoiConfigData, std::io::Error>
PoiConfig::from_json(json: &str) -> Result<PoiConfigData, serde_json::Error>
pub struct PoiGeometry
PoiGeometry::footprint(cx: f32, cz: f32, yaw: f32, hw: f32, hd: f32) -> [Vec2
PoiGeometry::reach(def: &PoiBuildingDef) -> f32
PoiGeometry::contains(poi: &PoiInstance, def: &PoiBuildingDef, x: f32, z: f32, margin: f32) -> bool
PoiGeometry::is_in_any_lot(pois: &[PoiInstance], config: &PoiConfigData, x: f32, z: f32, margin: f32) -> bool
PoiGeometry::to_local(poi: &PoiInstance, x: f32, z: f32) -> (f32, f32)
PoiGeometry::remove_cleared(pois: &[PoiInstance], props: Vec<PropInstance>, config: &PoiConfigData,) -> Vec<PropInstance>
pub struct PoiPlacer
PoiPlacer::place(generator: &WorldGenerator, config: &PoiConfigData, coord: IVec2,) -> Vec<PoiInstance>
PoiPlacer::has_slot(coord: IVec2, type_index: usize) -> bool
PoiPlacer::biome_weight(def: &PoiBuildingDef, biome: BiomeId) -> f32

world/src/poi_loot.rs
pub struct PoiLootConfig { cabin_crate_share: f32 } // Shape of data/poi_loot.json.
pub fn poi_loot_config() -> &'static PoiLootConfig // The POI loot config, loaded once. A broken file falls back to the defaults and prints a warning.
pub fn cabin_has_crates(seed: i32, poi_id: &str, share: f32) -> bool // True when the cabin `poi_id` in world `seed` gets crates. Each id draws once: below `share`
pub fn cabin_crates(generator: &WorldGenerator, pois: &[PoiInstance]) -> Vec<LootSpot> // The crates of every normal cabin among `pois` that is picked for crates. Each crate stands on

world/src/poi_pad.rs
pub const CABIN_ID: &str // The building id that gets a pad (data/poi.json buildings[0]).
pub struct PoiPadConfig { flat_margin_m: f32, blend_m: f32 } // Shape of data/poi_pad.json.
PoiPadConfig::from_json(json: &str) -> Result<Self, serde_json::Error>
PoiPadConfig::from_repo() -> Result<Self, String>
pub fn flat_half_extents(def: &PoiBuildingDef, cfg: &PoiPadConfig) -> (f32, f32) // Half extents (cabin frame) of the flat zone: the lot plus the flat margin.
pub fn pad_reach(def: &PoiBuildingDef, cfg: &PoiPadConfig) -> f32 // How far a point reaches into the pad's influence: flat zone plus blend band.
pub fn flat_distance(cabin: &PoiInstance, def: &PoiBuildingDef, cfg: &PoiPadConfig, x: f32, z: f32) -> f32 // Distance (metres) from a world point to the cabin's flat zone; 0 inside it.
pub fn pad_blend(raw: f32, x: f32, z: f32, cabins: &[PoiInstance], def: &PoiBuildingDef, cfg: &PoiPadConfig,) -> f32 // Height at one point after the cabin pads: each cabin pulls the ground to its floor level

world/src/poi_v10/cache.rs
pub fn store(seed: i32, pois: Vec<PoiInstance>) // Keeps the landmarks of one world seed.
pub fn chunk_pois(seed: i32, coord: IVec2) -> Vec<PoiInstance> // The landmarks whose spot lies in chunk `coord`. Empty when none were stored for `seed`.

world/src/poi_v10/config.rs
pub struct LandmarkDef { building: PoiBuildingDef, max_relief_m: f32, max_radius_m: f32, min_town_m: f32, tries: u32 } // One landmark: the same building fields as data/poi.json, plus the placement rules.
pub struct LandmarkConfig { landmarks: Vec<LandmarkDef> }
LandmarkConfig::from_json(json: &str) -> Result<Self, serde_json::Error>
LandmarkConfig::load_from_file(path: impl AsRef<Path>) -> Result<Self, String>
LandmarkConfig::building_defs(&self) -> Vec<PoiBuildingDef> // Building rules for the shared POI table. Chance 0 and no biome keep the random placer

world/src/poi_v10/mod.rs

world/src/poi_v10/place.rs
pub fn landmark_seed(world_seed: i32, id: &str) -> i32 // Seed for one landmark: the world seed mixed with the landmark id (FNV-1a).
pub fn landmark_yaw(seed: i32) -> f32 // A quarter-turn yaw (radians) from the seed.
pub fn find_spot(seed: i32, def: &LandmarkDef, origin: Vec2, accept: impl Fn(Vec2) -> bool,) -> Option<Vec2> // First spot of `def.tries` seeded draws inside the square of `max_radius_m` around `origin`
pub fn landmark_pois(world_seed: i32, defs: &[LandmarkDef], accept: impl Fn(&LandmarkDef, Vec2) -> Option<f32>,) -> Vec<PoiInstance> // One POI per landmark that finds a spot. `accept` returns the ground height for an allowed

world/src/poi_v10/prepare.rs
pub fn prepare(generator: &WorldGenerator, config: &LandmarkConfig) // Call once after the generator is built. Stores this world's landmarks for the chunk placer.

world/src/rail/data.rs
pub struct StationDef { town: String, name: String } // One station entry: the town it serves and the name shown on the sign.
pub struct RailData { track_half_width_m: f32, track_flatten_edge_m: f32, max_bed_offset_m: f32, point_spacing_m: f32, smooth_window_m: f32, station_margin_m: f32, platform_offset_m: f32, platform_length_m: f32, track_piece_m: f32, stations: Vec<StationDef>, route: Vec<String> } // Rail geometry and placement numbers (the running-train numbers are read by `game_player::train`).
RailData::load() -> Result<Self, String> // Loads `data/train.json` from the repo.
RailData::load_from_file(path: impl AsRef<Path>) -> Result<Self, String> // Loads the rail numbers from an explicit file.
RailData::from_json(json: &str) -> Result<Self, String> // Parses the rail numbers from JSON text.
RailData::station(&self, town: &str) -> Option<&StationDef> // The station entry for a town key.

world/src/rail/height.rs
pub struct RailHeightField { points: Vec<Vec2>, heights: Vec<f32>, line: Option<RailLine>, half_width: f32, edge: f32 } // The graded bed under the track: a smoothed height along the line, blended to the terrain at the edges.
RailHeightField::empty() -> Self // No track: sampling always returns None.
RailHeightField::build(line: &RailLine, data: &RailData, base_height: &dyn Fn(f32, f32) -> f32) -> Self // Builds the bed heights from the terrain under the line.
RailHeightField::sample(&self, x: f32, z: f32) -> Option<(f32, f32)> // The bed height and blend weight at `(x, z)`, or None away from the track.
RailHeightField::height_at(&self, x: f32, z: f32) -> Option<f32> // The bed height alone at `(x, z)`.

world/src/rail/line.rs
pub const CELL_M: f32 // Chunk cell size (the same 64 m as `WorldGenerator::CHUNK_SIZE`).
pub struct RailStation { town: String, name: String, pos: Vec2, inward: Vec2, yaw: f32, s: f32 } // A station on the line, with its place and distance from the loop start.
pub struct TrackPoint { pos: Vec2, tangent: Vec2, yaw: f32 } // A point on the track: position, unit tangent and the Godot yaw facing along it.
pub struct RailLine { points: Vec<Vec2>, cumulative: Vec<f32>, length: f32, stations: Vec<RailStation>, cells: HashMap<(i32, i32), Vec<usize>> } // The closed rail loop through the outer towns.
RailLine::empty() -> Self // No track (before the outer world is attached, and in unit tests).
RailLine::build(data: &RailData, towns: &[TownSite], origin: Vec2) -> Self // Builds the loop through the station anchors of `data.route`.
RailLine::stations(&self) -> &[RailStation] // The stations in route order.
RailLine::points(&self) -> &[Vec2] // Polyline points (the last point does not repeat the first).
RailLine::length(&self) -> f32 // Total loop length in metres.
RailLine::is_empty(&self) -> bool // True when no track was built.
RailLine::segment(&self, i: usize) -> (Vec2, Vec2) // Segment `i` (the last one closes the loop).
RailLine::segment_len(&self, i: usize) -> f32 // Segment length, closing the loop on the last segment.
RailLine::arc_at(&self, i: usize) -> f32 // Arc distance of polyline point `i` from the loop start.
RailLine::point_at(&self, s: f32) -> TrackPoint // The point `s` metres along the loop (wraps around).
RailLine::distance_to_line(&self, p: Vec2) -> Option<f32> // The shortest horizontal distance from `p` to the track, or None when no track is near.
RailLine::segments_in_chunk(&self, coord: IVec2) -> &[usize] // Segments touching chunk `coord` (for prop placement).
RailLine::station_near(&self, p: Vec2, max_dist: f32) -> Option<(usize, f32)> // The nearest station to `p` within `max_dist`, with its index and distance.
RailLine::station_index(&self, town: &str) -> Option<usize> // Station index for a town key.
pub fn chunk_of(p: Vec2) -> IVec2 // The chunk a world point falls in.

world/src/rail/mod.rs

world/src/rail/props.rs
pub const TRACK_MODEL: &str // Model names placed by the rail line.
pub const PLATFORM_MODEL: &str
pub const SHELTER_MODEL: &str
pub const SIGN_MODEL: &str
pub fn track_props_in_chunk(line: &RailLine, data: &RailData, coord: IVec2, height: &dyn Fn(f32, f32) -> f32,) -> Vec<PropInstance> // One track piece every `track_piece_m` metres of the segments touching `coord`.
pub fn station_props_in_chunk(line: &RailLine, data: &RailData, coord: IVec2, height: &dyn Fn(f32, f32) -> f32,) -> Vec<PropInstance> // The platform, shelter and sign of every station in `coord`.

world/src/random.rs
pub struct DotnetRandom { inext: usize, inextp: usize, seed_array: [i32; 56] }
DotnetRandom::new(seed: i32) -> Self
DotnetRandom::next_double(&mut self) -> f64
DotnetRandom::next(&mut self, max_value: i32) -> i32
DotnetRandom::next_range(&mut self, min: i32, max: i32) -> i32

world/src/rivers/carve.rs

world/src/rivers/mesh.rs
pub struct RiverWaterMesh { vertices: Vec<Vec3>, flow_dirs: Vec<Vec2>, indices: Vec<[u32; 3]> } // An indexed river water surface triangle mesh matching `LakeWaterMesh` format.
RiverWaterMesh::triangle_count(&self) -> usize
RiverWaterMesh::to_triangle_list(&self) -> Vec<Vec3> // Converts the indexed mesh into a non-indexed triangle list of 3D vertices.
RiverWaterMesh::to_triangle_list_with_flow(&self) -> Vec<(Vec3, Vec2)> // Converts the indexed mesh into a non-indexed triangle list with per-vertex flow direction.
pub fn build_river_water_mesh_near(rivers: &[River], bank_overlap_m: f32, center: Vec2, radius: f32,) -> RiverWaterMesh // Builds a quad-strip water mesh for all river segments within `radius` of `center`.

world/src/rivers/mod.rs
pub mod carve
pub mod mesh
pub mod path
pub struct RiverSeedSpec { name: String, start_angle_deg: f32, start_radius_m: f32, target_angle_deg: f32, target_radius_m: f32 } // Starting sector and downhill target direction for one river in `data/rivers.json`.
pub struct RiversData { step_m: f32, max_length_m: f32, core_margin_m: f32, sample_count: usize, sample_spread_deg: f32, max_turn_deg: f32, wiggle_deg: f32, wiggle_frequency: f32, target_pull: f32, width_start_m: f32, width_end_m: f32, depth_m: f32, bed_depth_factor: f32, bank_m: f32, mesh_bank_overlap_m: f32, grid_cell_m: f32, bridge_spans_m: Vec<f32>, crossing_merge_dist_m: f32, rivers: Vec<RiverSeedSpec> } // River pathing, carving, mesh, and bridge configuration loaded from `data/rivers.json`.
RiversData::load() -> Result<Self, String> // Loads `data/rivers.json` via `paths::try_repo_path`.
RiversData::load_from_file(path: impl AsRef<Path>) -> Result<Self, String> // Loads river configuration from an explicit file path.
RiversData::from_json(json: &str) -> Result<Self, String> // Parses and validates river configuration from a JSON string.
pub struct River { points: Vec<Vec2>, widths: Vec<f32>, water_levels: Vec<f32> } // One traced river polyline with per-vertex channel width and monotonic water surface height.
pub struct RiverNetwork { data: RiversData, rivers: Vec<River>, grid: SegmentGrid } // Generated outer-world river network with spatial indexing for carving, water queries, meshes, and crossings.
RiverNetwork::build(data: &RiversData, layout: &WorldLayout, seed: i32, origin: Vec2, base_height: &dyn Fn(f32, f32) -> f32,) -> RiverNetwork // Traces all rivers defined in `data` outside the preserved core using `base_height`.
RiverNetwork::from_rivers(data: &RiversData, rivers: Vec<River>) -> RiverNetwork // Builds an indexed river network from pre-constructed rivers.
RiverNetwork::rivers(&self) -> &[River]
RiverNetwork::data(&self) -> &RiversData
RiverNetwork::carve(&self, x: f32, z: f32) -> Option<(f32, f32)> // Returns `(bed_height, blend)` within `width/2 + bank_m` of any river, else `None`.
RiverNetwork::water_at(&self, x: f32, z: f32) -> Option<f32> // Returns the river water surface level when `(x, z)` lies over water, else `None`.
RiverNetwork::water_mesh_near(&self, center: Vec2, radius: f32) -> Vec<Vec3> // Builds a non-indexed `+Y`-facing triangle list for river surfaces within `radius` of `center`.
RiverNetwork::water_mesh_with_flow_near(&self, center: Vec2, radius: f32) -> Vec<(Vec3, Vec2)> // Builds a non-indexed `+Y`-facing triangle list with per-vertex flow directions within `radius` of `center`.
RiverNetwork::crossings(&self, roads: &RoadNetwork) -> Vec<(Vec2, f32, f32)> // Finds every road-river crossing as `(position, road_heading_yaw_rad, bridge_span_m)`.
RiverNetwork::crossings_for_polylines(&self, polylines: &[&[Vec2]]) -> Vec<(Vec2, f32, f32)> // Finds every crossing between arbitrary XZ road polylines and this river network.

world/src/rivers/path.rs

world/src/roads/build.rs

world/src/roads/index.rs

world/src/roads/mod.rs
pub enum RoadKind { Trail, Highway } // Surface and width classification of a road polyline.
RoadKind::width(self, data: &RoadsData) -> f32 // Returns the nominal road width in meters from `RoadsData`.
pub struct Road { kind: RoadKind, points: Vec<Vec2>, name: String } // A named road polyline in world XZ coordinates.
pub struct RoadsData { trailhead_margin: f32, trail_width: f32, highway_width: f32, point_spacing: f32, wiggle_m: f32, wiggle_frequency: f32, ring_radius_from_towns: f32 } // Road generation parameters loaded from `data/roads.json`.
RoadsData::load() -> Result<Self, String> // Loads `data/roads.json` via `paths::try_repo_path`.
RoadsData::load_from_file(path: impl AsRef<Path>) -> Result<Self, String> // Loads road parameters from an explicit file path.
RoadsData::from_json(json: &str) -> Result<Self, String> // Parses road parameters from a JSON string.
pub struct RoadNetwork { trailheads: Vec<Vec2>, roads: Vec<Road>, index: RoadSpatialIndex } // Procedural road network linking core trailheads and outer biome towns.
RoadNetwork::build(data: &RoadsData, towns: &[TownSite], layout: &WorldLayout, seed: i32, origin: Vec2,) -> Self // Builds all trailheads, highways, ring trails, and the 64 m spatial grid index.
RoadNetwork::roads(&self) -> &[Road] // Returns all generated highways and ring trails.
RoadNetwork::distance_to_road(&self, p: Vec2) -> Option<(f32, RoadKind)> // Returns the horizontal distance (m) and kind of the nearest road within 30 m of `p`.
RoadNetwork::trailheads(&self) -> &[Vec2] // Returns the world XZ coordinates of the sector trailheads outside the blend band.

world/src/scatter.rs

world/src/scatter/coverage.rs
ScatterPlacer::is_core_chunk(generator: &WorldGenerator, coord: IVec2) -> bool // True when all four corners of the chunk square sit inside `core_radius` (`outer == 0`).
ScatterPlacer::forest_coverage(generator: &WorldGenerator, coord: IVec2) -> f32

world/src/scatter/ground.rs
ScatterPlacer::ground_normal(generator: &WorldGenerator, x: f32, z: f32) -> Vec3
ScatterPlacer::ground_normal_unpadded(generator: &WorldGenerator, x: f32, z: f32) -> Vec3 // Same as `ground_normal` but without the POI cabin pads (used by POI placement).

world/src/scatter/placement.rs
pub struct ScatterPlacer
ScatterPlacer::place(generator: &WorldGenerator, config: &ScatterConfigData, coord: IVec2,) -> Vec<PropInstance> // Legacy core-only scatter path (forest/plains from `data/scatter.json`).
ScatterPlacer::place_with_registry(generator: &WorldGenerator, config: &ScatterConfigData, registry: &BiomeRegistry, coord: IVec2,) -> Vec<PropInstance> // Biome-aware scatter path:

world/src/scatter/seed.rs
ScatterPlacer::stable_seed(world_seed: i32, coord: IVec2) -> i32

world/src/scatter/types.rs
pub struct PropInstance { model: String, position: Vec3, yaw: f32, scale: f32 } // One scattered tree, rock or bush. Position is in world space.
PropInstance::new(model: impl Into<String>, position: Vec3, yaw: f32, scale: f32) -> Self
PropInstance::is_tree(&self) -> bool // True for trees (model names start with "tree" or "pine_"). Only trees can be chopped down.
pub struct ScatterRule { model: String, per_chunk: i32, scale: [f32; 2], min_spacing: f32, max_slope: f32, chance: f32 } // One kind of prop to scatter in a biome, read from data/scatter.json.
pub struct ScatterVisibility { tree: f32, tree_lod1: f32, tree_lod2: f32, rock: f32, bush: f32, bush_lod1: f32, ground: f32, prop: f32 }
pub struct ScatterLootData { crate_chance_per_chunk: f32, second_crate_chance: f32, min_distance_from_props: f32, min_ground_flatness: f32 }
pub struct ScatterConfigData { forest: Vec<ScatterRule>, plains: Vec<ScatterRule>, spawn_clear_radius: f32, visibility: ScatterVisibility, loot: ScatterLootData } // Shape of data/scatter.json.
ScatterConfigData::add_forest_clutter(&mut self, clutter: &ScatterConfigData) // Adds the forest rules of `clutter` (R77: data/scatter_clutter.json) after the Godot rules.
ScatterConfigData::rules(&self, biome: BiomeId) -> &[ScatterRule]
pub struct ScatterConfig
ScatterConfig::load_from_file(path: impl AsRef<Path>) -> Result<ScatterConfigData, std::io::Error>
ScatterConfig::from_json(json: &str) -> Result<ScatterConfigData, serde_json::Error>

world/src/seasons/calendar.rs
pub enum Season { Spring, Summer, Autumn, Winter } // The four seasons of the year, in order.
Season::index(self) -> usize // Position in the year (0 spring .. 3 winter).
Season::key(self) -> &'static str // The data key (`"spring"` .. `"winter"`).
Season::from_key(key: &str) -> Option<Season> // The season for a data key, if it is one.
pub fn year_day(day: i32) -> i64 // Zero-based day of the year for a 1-based game day (day 1 is 0; day 0 or less counts as day 1).
pub fn season_index(day: i32, days_per_season: u32) -> usize // Index of the season (0..4) that `day` falls in.
pub fn season_of(day: i32, days_per_season: u32) -> Season // The season that `day` falls in.
pub fn season_fraction(day_f: f32, days_per_season: u32) -> f32 // How far `day_f` is through its season, `0..1`. `day_f` is a day number with the hour as a

world/src/seasons/config.rs
pub struct SeasonDef { name: String, temp_offset_c: f32, crop_growth: f32, snow: f32, weather_mult: HashMap<String, f32> } // What one season does, from `data/seasons.json`.
pub struct SeasonsData { days_per_season: u32, snow_blend_days: f32, seasons: [SeasonDef; Season::COUNT] } // The whole of `data/seasons.json`: four seasons that drive temperature, weather, snow and crops.
SeasonsData::load() -> Result<Self, String> // Loads `data/seasons.json` via `paths::repo_path`.
SeasonsData::load_from_file(path: impl AsRef<Path>) -> Result<Self, String> // Loads the seasons from an explicit file path.
SeasonsData::from_json(text: &str) -> Result<Self, String> // Parses and validates `data/seasons.json` text.
SeasonsData::days_per_season(&self) -> u32 // Days in one season (a year is four of them).
SeasonsData::snow_blend_days(&self) -> f32 // Days over which snow fades in and out at the edges of a snowy season.
SeasonsData::season(&self, season: Season) -> &SeasonDef // One season's definition.
SeasonsData::season_for_day(&self, day: i32) -> Season // The season of a 1-based game day.
SeasonsData::temp_offset_c(&self, season: Season) -> f32 // Added to the ambient temperature in degrees Celsius.
SeasonsData::crop_growth(&self, season: Season) -> f32 // Crop growth speed (0 = none).
SeasonsData::weather_mult(&self, season: Season, kind: WeatherKind) -> f32 // Weight of one weather kind in `season` (1 = unchanged, 0 = never).
SeasonsData::weather_weights(&self, season: Season) -> [f32 // All weather weights of `season`, indexed by `WeatherKind::index`.
SeasonsData::snow_at(&self, season: Season, day_f: f32) -> f32 // Snow cover 0..1 at `day_f` (a day number with the hour as a fraction). A snowy season
pub fn seasons_data() -> &'static SeasonsData // The seasons data, loaded once from `data/seasons.json`. A broken file (or a missing repo)

world/src/seasons/effects.rs
pub fn temperature_offset(ambient_c: f32, offset_c: f32) -> f32 // Adds the season's temperature offset to an ambient temperature in degrees Celsius.
pub fn adjust_weather(weights: &[f32 // Scales one weather kind by the season's weights: a kind the season never brings becomes

world/src/seasons/mod.rs

world/src/seasons/state.rs
pub const SAVE_ID: &str // Save key of the season state in `systems.extra`.
pub struct SeasonsState { data: SeasonsData, season: Season, snow: f32 } // The current season and the snow cover it brings.
SeasonsState::new(data: SeasonsData) -> Self // A season state at the start of the first day.
SeasonsState::from_cached() -> Self // A season state with the data of `data/seasons.json` (loaded once).
SeasonsState::update(&mut self, day: i32, hour: f32) -> bool // Follows the clock. Returns true when the season changed.
SeasonsState::season(&self) -> Season // The season now.
SeasonsState::season_name(&self) -> &str // The season's display name (shown next to the HUD clock).
SeasonsState::snow(&self) -> f32 // Snow cover now, 0..1.
SeasonsState::temp_offset_c(&self) -> f32 // Added to the ambient temperature in degrees Celsius.
SeasonsState::crop_growth(&self) -> f32 // Crop growth speed (0 = none in winter).
SeasonsState::weather_weights(&self) -> [f32 // Weather weight per kind for the season.
SeasonsState::to_save(&self) -> Value // The season state as saved in `systems.extra["seasons"]`.
SeasonsState::from_save(&mut self, saved: Option<&Value>) // Reads a saved season state (absent in old saves: the clock decides it).

world/src/settlement.rs
pub struct SettlementConfigData { search_radius_chunks: i32, lot_size: f32, flat_radius: f32, blend_radius: f32, relief_limit: f32, cliff_check_radius: f32, max_slope_deg: f32, clear_radius: f32, safe_zone_half: f32, safe_zone_padding: f32, respawn_offset: [f32; 2], guard_range: f32, guard_sight_interval: f32, guard_fire_interval: f32, guard_damage: f32, guard_miss_chance: f32, guard_eye_height: f32, npc_models: HashMap<String, String> } // Shape of data/settlements.json.
SettlementConfigData::validate(&self) -> Result<(), String>
pub struct SettlementConfig
SettlementConfig::load_from_file(path: impl AsRef<Path>) -> Result<SettlementConfigData, std::io::Error>
SettlementConfig::from_json(json: &str) -> Result<SettlementConfigData, serde_json::Error>
pub struct SettlementSite { id: String, center: Vec3, yaw: f32 } // One walled camp placed from the seed. Center is the ground point (Y = flattened ground height).
SettlementSite::new(id: impl Into<String>, center: Vec3, yaw: f32) -> Self
SettlementSite::chunk(&self) -> IVec2 // The chunk that holds the centre.
SettlementSite::respawn_point(&self, cfg: &SettlementConfigData) -> Vec3 // Where the player stands after a new game or respawn.
SettlementSite::local(&self, x: f32, y: f32, z: f32) -> Vec3 // Converts a point in the settlement's own axes to the world (yaw only, no tilt).
SettlementSite::contains(&self, p: Vec3, padding: f32, cfg: &SettlementConfigData) -> bool // True when a world point is inside the safe zone box (plus the padding when given).
pub struct SettlementGround // Pure ground rules for settlements: the flattened pad under the lot.
SettlementGround::flatten(raw: f32, x: f32, z: f32, sites: &[SettlementSite], cfg: &SettlementConfigData,) -> f32 // Blends the raw height toward the site's pad height. Flat inside FlatRadius, normal past BlendRadius.
SettlementGround::nearest_box_distance(sites: &[SettlementSite], x: f32, z: f32) -> f32 // Box distance (metres) from a point to the nearest camp centre, or f32::MAX with no camps.
SettlementGround::box_distance(site: &SettlementSite, x: f32, z: f32) -> f32 // Distance from the centre in the box sense: the larger of the two axis offsets.
SettlementGround::in_clear_zone(sites: &[SettlementSite], x: f32, z: f32, margin: f32, clear_radius: f32) -> bool // True when a point falls inside any site's clear zone, grown by margin.
SettlementGround::remove_props(sites: &[SettlementSite], props: Vec<crate::scatter::PropInstance>, clear_radius: f32,) -> Vec<crate::scatter::PropInstance>
SettlementGround::remove_crates(sites: &[SettlementSite], crates: Vec<crate::loot::LootSpot>, clear_radius: f32,) -> Vec<crate::loot::LootSpot>
SettlementGround::remove_pois(sites: &[SettlementSite], pois: Vec<crate::poi::PoiInstance>, poi_cfg: &crate::poi::PoiConfigData, clear_radius: f32,) -> Vec<crate::poi::PoiInstance>
pub struct SettlementPlacer // Finds the settlement site from the seed.
SettlementPlacer::find(generator: &WorldGenerator, cfg: &SettlementConfigData) -> SettlementSite

world/src/sewers/config.rs
pub struct SewersConfig { door_width_m: f32, door_height_m: f32, stair_rise_m: f32, water_level_m: f32, water_speed_multiplier: f32, walkway_above_water_m: f32, walkway_width_m: f32, pipe_radius_m: f32, colors: SewerColors, spaces: Vec<SpaceDef>, links: Vec<LinkDef>, lamps: Vec<LampDef>, props: Vec<PropDef>, loot: Vec<LootDef>, zombies: ZombiesDef, site: SiteConfig } // The whole sewers: wall sizes, water, spaces, links, lamps, props, loot, zombies and where the
pub struct SpaceDef { id: String, kind: SpaceKind, min: [f32; 3], max: [f32; 3], open_sides: Vec<String>, water: bool } // One box of the sewers: its id, kind, corners (sewers-local metres) and whether it holds the
SpaceDef::min_vec(&self) -> Vec3
SpaceDef::max_vec(&self) -> Vec3
pub struct LinkDef { from: String, to: String } // Two spaces joined by a doorway.
pub struct LampDef { space: String, at: [f32; 3], flicker: bool } // One lamp: in which space, where (sewers-local) and whether it flickers.
pub struct PropDef { model: String, space: String, at: [f32; 3], yaw_deg: f32, solid: bool } // One piece of furniture: model id, space, place, turn and whether it gets a simple box collider
pub struct LootDef { space: String, at: [f32; 3], table: String, model: Option<String>, count: u32 } // One loot container: space, place, loot table, drawn model and how many rolls it holds.
pub struct ZombiesDef { max_awake: u32, respawn_days: u32, default_kind: String, min_start_dist_m: f32, points: Vec<ZombiePointDef> } // Zombies inside the sewers: awake cap, respawn and the fixed spawn points.
pub struct ZombiePointDef { id: String, space: String, at: [f32; 3], kind: Option<String> } // One spawn point: stable id, space, place, optional kind override.
pub struct SiteConfig { city_max_dist_m: f32, pad_half_m: [f32; 2] } // Where the manhole stands in New Halden.
pub struct SewerColors { tunnel: [u8; 3], junction: [u8; 3], pump: [u8; 3], ladder: [u8; 3], manhole: [u8; 3], floor: [u8; 3], ceiling: [u8; 3], water: [u8; 3], walkway: [u8; 3], pipe: [u8; 3] } // The sewers' palette (brick by kind, floors, ceilings, water, walkways, pipes).
SewersConfig::from_json(text: &str) -> Result<Self, String> // Parses the config from JSON text and checks every id it names.
SewersConfig::load() -> Result<Self, String> // Loads `data/sewers.json` from the repo.

world/src/sewers/layout.rs
pub enum SpaceKind { Tunnel, Junction, Pump, Ladder, Manhole } // What a space is for (it picks the brick colour and what the mesh adds).
pub struct Space { id: String, kind: SpaceKind, min: Vec3, max: Vec3, water: bool } // One box space of the sewers, in sewers-local metres.
Space::centre(&self) -> Vec3
Space::size(&self) -> Vec3
Space::floor_y(&self) -> f32
Space::long_axis(&self) -> usize // The long horizontal axis: 0 = x, 1 = z (the water channel and pipes run along it).
Space::contains(&self, p: Vec3) -> bool // True when the point is inside the box (faces count as inside).
Space::distance(&self, p: Vec3) -> f32 // Distance from the point to the box (0 inside).
pub struct Link { a: usize, b: usize } // Two spaces joined by a doorway.
pub struct SewerLayout { spaces: Vec<Space>, links: Vec<Link>, adjacent: Vec<Vec<usize>>, water_level: f32 } // The whole sewers layout: its spaces, its links and the adjacency lists.
SewerLayout::new(cfg: &SewersConfig) -> Self // Builds the layout from the data (the config was validated first).
SewerLayout::spaces(&self) -> &[Space]
SewerLayout::links(&self) -> &[Link]
SewerLayout::neighbours(&self, part: usize) -> &[usize]
SewerLayout::space_index(&self, id: &str) -> Option<usize> // The space with this id.
SewerLayout::part_at(&self, p: Vec3) -> Option<usize> // The first space holding the point, if any.
SewerLayout::distance(&self, p: Vec3) -> f32 // Distance from the point to the nearest space (0 inside one).
SewerLayout::water_level(&self) -> f32 // The water surface height.
SewerLayout::water_at(&self, p: Vec3) -> Option<f32> // How deep the point is in the water channel (None when it is dry: on a walkway, in a junction
SewerLayout::water_spaces(&self) -> Vec<usize> // The spaces holding the water channel, in data order.
SewerLayout::hops_from(&self, part: usize) -> Vec<usize> // Graph steps from one space to every space (`usize::MAX` when unreachable).
SewerLayout::all_bounds(&self) -> (Vec3, Vec3) // Bounds (min, max) of the whole sewers.
SewerLayout::of_kind(&self, kind: SpaceKind) -> Vec<usize> // The spaces of one kind, in data order.

world/src/sewers/mesh.rs
pub struct SewerBlockMesh { positions: Vec<Vec3>, indices: Vec<u32>, colors: Vec<[u8; 4]>, bounds: (Vec3, Vec3), parts: Vec<usize>, collider_tris: Vec<[u32; 3]> } // One space's mesh: triangles facing the air, vertex colours, the part it belongs to and the
pub fn build_space(cfg: &SewersConfig, layout: &SewerLayout, part: usize) -> SewerBlockMesh // Builds one space's mesh.

world/src/sewers/mod.rs

world/src/sewers/site.rs
pub struct SewerSite { origin: Vec3, yaw: f32 } // Placement of the manhole: its world position (y = street height there) and the yaw.
SewerSite::to_world(&self, local: Vec3) -> Vec3 // Sewers-local metres to world. Forward is `(-sin yaw, -cos yaw)` (AGENTS.md rule 5), so
SewerSite::to_local(&self, world: Vec3) -> Vec3 // World metres to sewers-local (the inverse of `to_world`).
pub struct SewerPlacement { cfg: SewersConfig, site: SewerSite } // The placed sewers: its layout data and where the manhole stands. Stored once on the world
pub fn yaw_facing_xz(dx: f32, dz: f32) -> f32 // The yaw that faces (dx, dz) in Rotland's convention: forward = (-sin yaw, -cos yaw).
pub fn place_in_city(cfg: &SewersConfig, city: &CityLayout, ground: impl Fn(f32, f32) -> f32,) -> Option<SewerSite> // Places the manhole on the street segment nearest the city centre.

world/src/terrain_paint.rs
pub struct TerrainPaint { paint: GroundPaint, hue: GodotNoise, patch_broad: GodotNoise, patch_fine: GodotNoise } // Paints chunk triangles for both the exact core world and outer biomes.
pub struct ChunkPaintContext<'a> { coord: IVec2, heights: &'a [f32], forests: &'a [f32], settlements: &'a [SettlementSite], config: &'a SettlementConfigData, city: Option<&'a CityLayout>, city_ground: Option<&'a CityGround>, lake: Option<&'a LakeLayout>, registry: &'a BiomeRegistry, roads: Option<&'a RoadNetwork>, rivers: Option<&'a RiverNetwork>, towns: &'a [TownSite], metro: Option<&'a MetroWorld>, mine: Option<&'a crate::mine::MinePlacement> } // Per-chunk context passed to triangle painting so `emit_triangle` stays concise.

world/src/terrain_paint/biome_colour.rs

world/src/terrain_paint/outer.rs

world/src/terrain_paint/paint.rs
TerrainPaint::new(seed: i32) -> Self
TerrainPaint::build_triangles(&self, ctx: &ChunkPaintContext<'_>, biome_at: &dyn Fn(f32, f32) -> BiomeSample,) -> Vec<GroundTriangle>

world/src/terrain_shape.rs
pub struct TerrainShape { height: GodotNoise, detail: GodotNoise, biome_noises: [BiomeNoise; BiomeId::COUNT], dune: GodotNoise } // Evaluates core and outer-biome ground elevations using a single shared core height formula.
TerrainShape::new(seed: i32, registry: &BiomeRegistry) -> Self
TerrainShape::raw_core_height(&self, x: f32, z: f32, core_forest: f32) -> f32 // Unflattened core height shared by `raw_height` and `sample` (bit-for-bit identical to legacy).
TerrainShape::raw_height(&self, x: f32, z: f32, core_forest: f32, biome_sample: &BiomeSample, registry: &BiomeRegistry,) -> f32 // Unflattened height including outer biome blending.
TerrainShape::sample_height(&self, x: f32, z: f32, core_forest: f32, biome_sample: &BiomeSample, registry: &BiomeRegistry, settlements: &[SettlementSite], config: &SettlementConfigData, city: Option<&CityLayout>, city_ground: Option<&CityGround>, lake: Option<&LakeLayout>, raw_height_fn: &dyn Fn(f32, f32) -> f32,) -> f32 // Full ground height with city/road/settlement/lake flattening inside the core.

world/src/time.rs
pub struct ClockChanges { hours_passed: Vec<u32>, days_started: Vec<i32>, night_started: bool, day_break: bool } // Records what transitions occurred when the clock advanced.
pub struct Clock { hour: f32, day: i32, minutes_per_game_hour: f32, elapsed_hours: f64 } // The in-game clock.
Clock::new() -> Self
Clock::is_night(&self) -> bool // Night runs from 20:00 to 05:00.
Clock::set_time(&mut self, hour: f32) // Jumps straight to an hour (wrapped to [0, 24)) without raising events.
Clock::format_clock(hour: f32) -> String // "21:30" for a fractional hour.
Clock::format(&self) -> String // Formats the clock's current hour.
Clock::advance(&mut self, dt: f32) -> ClockChanges // Advances the clock by `dt` real seconds (converted via `minutes_per_game_hour`).
Clock::advance_hours(&mut self, hours: f32) -> ClockChanges // Moves the clock forward by some in-game hours, crossing whole hours in order.

world/src/towns/clutter.rs
pub struct ClutterData { per_lot_min: usize, per_lot_max: usize, street_clear_m: f32, wall_offset_min_m: f32, wall_offset_max_m: f32, min_spacing_m: f32, road_clear_m: f32, scale_range: [f32; 2], biomes: BTreeMap<String, Vec<String>> } // Per-biome town clutter config loaded from the `clutter` block of `data/towns.json`.
ClutterData::load_embedded() -> &'static Self // Returns the cached `clutter` config from `data/towns.json`.
pub fn place(town: &TownSite, data: &ClutterData, seed: i32) -> Vec<PropInstance> // Places 2–5 biome-appropriate clutter props around each building lot in `town`.
pub fn place_in_chunk(town: &TownSite, coord: IVec2, seed: i32, height: impl Fn(f32, f32) -> f32, road_dist: impl Fn(Vec2) -> Option<(f32, RoadKind)>,) -> Vec<PropInstance> // Filters `place` output to `coord`, drops props on roads, and snaps `y` via `height`.

world/src/towns/horse_dealer.rs
pub struct HorseDealerSpot { x: f32, y: f32, floor_y: f32, yaw: f32 } // Lot-local spot of the horse dealer: `x` = right of the shop, `y` = forward (both in m, like the
pub struct HorseDealerPlace { position: Vec3, yaw: f32 } // World-space spot of the horse dealer in one town.
pub fn horse_dealer_spawn(site: &TownSite, data: &TownsData, ground_y: f32) -> Option<HorseDealerPlace> // Where the horse dealer stands in `site`, on the ground at `ground_y`. `None` when the town has

world/src/towns/interior.rs
pub struct InteriorsConfig { door_clear_m: f32, footprint_margin_m: f32, buildings: BTreeMap<String, InteriorBuilding> } // Interior furniture placement config loaded from `data/towns.json`.
pub struct InteriorBuilding { floor_y: f32, count: [usize; 2], doors: Vec<[f32; 2]>, spots: Vec<InteriorSpot> } // Per-building interior floor height, door locations, and candidate furniture spots.
pub struct InteriorSpot { x: f32, y: f32, yaw: f32, models: Vec<String> } // One candidate furniture spot in building-local space (`x` = right, `y` = forward/+Y in Blender).
pub fn place(lot: &TownLot, data: &TownsData, seed: i32) -> Vec<PropInstance> // Places 3-6 interior furniture props inside `lot` at the building's floor height,

world/src/towns/lots.rs
pub fn yaw_from_forward(forward: Vec2) -> f32 // Converts a unit XZ facing direction to Godot yaw where `forward = (-sin yaw, -cos yaw)`.
pub fn generate_lots(def: &TownDef, data: &TownsData, center: Vec2, street_dir: Vec2, seed: i32,) -> Vec<TownLot> // Generates non-overlapping building lots (and optional boardwalk sections) along both sides

world/src/towns/mod.rs
pub mod clutter
pub mod horse_dealer
pub mod interior
pub mod lots
pub mod place
pub const BOARDWALK_MODEL: &str // Model name for boardwalk strip lots in swamp towns.
pub const GUN_SHOP_MODEL: &str // Model name for the unique gun shop lot in every town.
pub struct ShopkeeperSpot { building: String, x: f32, y: f32, floor_y: f32, yaw: f32 } // Building-local counter spot for a town gun shopkeeper (`x` = right, `y` = forward/+Y in Blender).
pub struct TownShopkeeper { id: String, town_key: String, town_name: String, position: Vec3, yaw: f32 } // World-space spawn info for a town gun shopkeeper (`shopkeeper_<town_key>`).
pub struct TownsData { placement: PlacementConfig, footprints: BTreeMap<String, [f32; 2]>, towns: Vec<TownDef>, shopkeeper: ShopkeeperSpot, horse_dealer: horse_dealer::HorseDealerSpot, interiors: interior::InteriorsConfig } // Root schema for `data/towns.json`.
pub struct PlacementConfig { spiral_step_m: f32, spiral_max_m: f32, street_setback_m: f32, boardwalk_offset_m: f32, boardwalk_step_m: f32 } // Shared placement and street-layout parameters from `data/towns.json`.
pub struct TownDef { key: String, name: String, biome: String, distance_m: f32, radius: f32, street_length: f32, lot_spacing: f32, boardwalk: bool, buildings: Vec<BuildingEntry>, loot_tables: BTreeMap<String, String> } // One town entry in `data/towns.json`.
pub struct BuildingEntry { model: String, weight: f32, unique: bool, max_count: Option<usize> } // Weighted building rule for a town.
pub struct TownSite { key: String, name: String, biome: BiomeId, center: Vec2, radius: f32, street_dir: Vec2, lots: Vec<TownLot> } // A placed outer-biome town with its main street direction and building lots.
pub struct TownLot { building: String, pos: Vec2, yaw: f32, footprint: Vec2, loot_table: String } // One building or boardwalk lot inside a `TownSite`.
TownsData::from_json(raw: &str) -> Result<Self, serde_json::Error> // Parses `TownsData` from JSON text.
TownsData::load_embedded() -> Self // Loads the compiled-in `data/towns.json`.
TownsData::footprint(&self, model: &str) -> Vec2 // Returns the half-extent footprint (local X along street, local Z perpendicular) for `model`.
TownDef::biome_id(&self) -> Option<BiomeId> // Resolves the town's biome key to a `BiomeId`.
TownSite::contains_point(&self, p: Vec2) -> bool // Returns true if XZ point `p` lies inside the town's circular radius.
TownSite::indoors(&self, p: Vec2) -> bool // Returns true if XZ point `p` lies inside any enclosed building lot (excluding boardwalks).
TownSite::gun_shop_lot(&self) -> Option<&TownLot> // Returns the `gun_shop` lot in this town, if present.
TownSite::shopkeeper_spawn(&self, data: &TownsData, ground_y: f32) -> Option<TownShopkeeper> // Computes the world-space position and yaw for `shopkeeper_<town_key>` inside `gun_shop`.
TownLot::forward(&self) -> Vec2 // Unit forward direction on the XZ plane using Godot yaw convention `(-sin yaw, -cos yaw)`.
TownLot::corners(&self) -> [Vec2 // Four world-space XZ corners of the oriented lot rectangle.
TownLot::aabb(&self) -> (Vec2, Vec2) // World-space axis-aligned bounding box `(min, max)` on XZ.
TownLot::contains_point(&self, p: Vec2) -> bool // Returns true if XZ point `p` is inside this oriented lot rectangle.
TownLot::overlaps(&self, other: &TownLot) -> bool // Separating-axis overlap check between two oriented town lots (matches `VillageLot::overlaps`).

world/src/towns/place.rs
pub struct LayoutFrame { reference_dir: Vec2, min_outer_radius: f32, sector_angles_deg: Vec<(BiomeId, f32)> } // Extracted world-layout parameters needed for pure town placement.
pub fn place_towns(data: &TownsData, layout: &WorldLayout, seed: i32, origin: Vec2, flat_check: &dyn Fn(Vec2, f32) -> bool,) -> Vec<TownSite> // Places all towns defined in `data` into their outer biome sectors outside `core_radius + blend_band`.
pub fn place_towns_in_frame(data: &TownsData, frame: &LayoutFrame, seed: i32, origin: Vec2, flat_check: &dyn Fn(Vec2, f32) -> bool,) -> Vec<TownSite> // Places all towns using an explicit `LayoutFrame` (shared core used by `place_towns` and unit tests).
pub fn sector_center_dir(frame: &LayoutFrame, biome: BiomeId) -> Vec2 // Computes the unit XZ direction of `biome`'s sector centre by rotating `reference_dir`
pub fn rotate_xz_ccw_from_above(dir: Vec2, angle_deg: f32) -> Vec2 // Rotates an XZ vector counter-clockwise by `angle_deg` when viewed from `+Y` looking down.

world/src/weather/data.rs
pub struct WeatherWeight { kind: WeatherKind, weight: f32 } // Weighted weather entry for a single biome in `data/weather.json`.
pub struct WeatherKindDef { why: String, fog_mult: f32, visibility: f32, noise_mask: f32, wind: f32, particles_per_m3: f32, tint: [f32; 3] } // Gameplay and visual parameters for one weather kind loaded from `data/weather.json`.
pub struct WeatherData { fade_seconds: f32, min_spell_seconds: f32, max_spell_seconds: f32, biomes: [Vec<WeatherWeight>; BiomeId::COUNT], kinds: [WeatherKindDef; WeatherKind::COUNT] } // Validated weather rules and per-biome probability tables loaded from `data/weather.json`.
WeatherData::load() -> Result<Self, String> // Loads `data/weather.json` via `paths::repo_path`.
WeatherData::load_from_file(path: impl AsRef<Path>) -> Result<Self, String> // Loads weather definitions from an explicit file path.
WeatherData::from_json(json: &str) -> Result<Self, String> // Parses and validates weather definitions from a JSON string.
WeatherData::biome_weights(&self, biome: BiomeId) -> &[WeatherWeight] // Returns the weighted weather list for `biome`.
WeatherData::biome_allows(&self, biome: BiomeId, kind: WeatherKind) -> bool // Returns true if `kind` appears with positive weight in `biome`'s weather list.
WeatherData::kind(&self, kind: WeatherKind) -> &WeatherKindDef // Returns the definition for `kind`. Never panics because `from_json` validates all 5 kinds.
WeatherData::with_weight_multipliers(&self, mult: &[f32 // A copy of these weather rules with each kind's biome weight multiplied (the season hook:

world/src/weather/follow.rs
WeatherState::follow_front(&mut self, kind: WeatherKind, intensity: f32, wind_angle: Option<f32>, dt_game_seconds: f32, data: &WeatherData,) // Sets the weather to a front's `kind` and `intensity` (0..1). `wind_angle` (radians) turns the

world/src/weather/front/config.rs
pub struct FrontWeight { front: FrontKind, weight: f32 } // One weighted entry of the front table.
pub enum FrontKind { Calm, Rain, Storm, Snow } // What a front brings. `Calm` is clear sky; the others become a weather kind per biome.
pub struct FrontConfig { period_days: f32, calm_first_days: f32, build_share: f32, clear_share: f32, peak_min: f32, table: Vec<FrontWeight>, cold_biomes: Vec<String>, desert_biomes: Vec<String> } // Validated front settings.
FrontConfig::from_json(text: &str) -> Result<Self, String> // Parses and validates the JSON text.
FrontConfig::load() -> Result<Self, String> // Loads `data/weather_fronts.json` from the repository.

world/src/weather/front/mod.rs

world/src/weather/front/schedule.rs
pub struct FrontSample { front: FrontKind, strength: f32, wind_angle: f32, index: u64 } // What the schedule says for one moment.
pub fn unit_hash(seed: i32, index: u64, salt: u64) -> f32 // Uniform value in `0..1` from `(seed, index, salt)` (splitmix64 finaliser; same input, same value).
pub fn smooth01(t: f32) -> f32 // Smooth 0..1 ramp (`x*x*(3-2x)`).
pub fn envelope(phase: f32, build_share: f32, clear_share: f32) -> f32 // Build-up, peak and clearing envelope for `phase` (0..1 through the front).
pub fn sample(cfg: &FrontConfig, seed: i32, day_f: f32) -> FrontSample // The front that `day_f` (days since the start of day 1, may be fractional) belongs to.
pub fn weather_for(cfg: &FrontConfig, sample: &FrontSample, biome_key: &str) -> (WeatherKind, f32) // The weather kind and intensity for a front in a biome (`biome_key`, e.g. `"snow"`).

world/src/weather/kind.rs
pub enum WeatherKind { Clear, Rain, Snow, Sandstorm, Fog, Storm } // Weather conditions supported across the world's biomes.
WeatherKind::key(self) -> &'static str
WeatherKind::from_key(key: &str) -> Option<WeatherKind>
WeatherKind::index(self) -> usize

world/src/weather/metrics.rs
WeatherState::fog_mult(&self) -> f32 // Fog distance multiplier blended between clear (`1.0`) and the current kind by `intensity`.
WeatherState::visibility(&self) -> f32 // Sight range multiplier (`0.0..=1.0`) blended between clear and the current kind by `intensity`.
WeatherState::noise_mask(&self) -> f32 // Acoustic masking factor (`0.0..=1.0`) blended between clear and the current kind by `intensity`.

world/src/weather/mod.rs
pub mod data
pub mod front
pub struct WeatherState { kind: WeatherKind, intensity: f32, wind: Vec2, seed: i32, rng_calls: u64, phase: TransitionPhase, fade_t: f32, spell_remaining: Option<f32>, wind_angle_rad: f32, wind_drift_phase: f32, wind_drift_sign: f32, rng: Option<DotnetRandom>, cached_metrics: Option<CachedMetrics> } // Deterministic, saveable weather simulation driven by biome weather tables.

world/src/weather/state.rs
WeatherState::new(seed: i32) -> Self // Creates a new weather simulation starting in clear weather from a deterministic seed.
WeatherState::set_weather(&mut self, kind: WeatherKind, intensity: f32, data: &WeatherData) // Forces the weather state to a specific kind and intensity (for CLI flags or tests).

world/src/weather/transition.rs
WeatherState::update(&mut self, dt_game_seconds: f32, biome: BiomeId, data: &WeatherData) // Advances the weather simulation by `dt_game_seconds` inside `biome`.
