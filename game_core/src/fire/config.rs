//! Numbers for the fire model from `data/fire.json` (R89).

use serde::Deserialize;

/// What a ground cell is made of, for fire. Bare ground, roads, water, stone and snow never burn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FuelKind {
    Grass,
    Bush,
    Wood,
    Bare,
    Road,
    Water,
    Stone,
    Snow,
}

/// How one fuel kind burns (an entry of `fuel` in `data/fire.json`).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct FuelDef {
    pub burnable: bool,
    /// Seconds a cell of this fuel burns before it is char.
    pub burn_s: f32,
    /// Multiplier on how fast fire jumps from this fuel to a neighbour.
    pub spread_mul: f32,
}

/// The fuel table: one entry per fuel kind.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct FuelTable {
    pub grass: FuelDef,
    pub bush: FuelDef,
    pub wood: FuelDef,
    pub bare: FuelDef,
    pub road: FuelDef,
    pub water: FuelDef,
    pub stone: FuelDef,
    pub snow: FuelDef,
}

impl FuelTable {
    /// The burn rules for one fuel kind.
    pub fn def(&self, kind: FuelKind) -> FuelDef {
        match kind {
            FuelKind::Grass => self.grass,
            FuelKind::Bush => self.bush,
            FuelKind::Wood => self.wood,
            FuelKind::Bare => self.bare,
            FuelKind::Road => self.road,
            FuelKind::Water => self.water,
            FuelKind::Stone => self.stone,
            FuelKind::Snow => self.snow,
        }
    }
}

/// Hurt per second from fire (the `damage` entry).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct FireDamage {
    /// Flames below this intensity do not hurt (0..1).
    pub min_intensity: f32,
    pub zombie_per_s: f32,
    pub player_per_s: f32,
}

/// Molotov numbers (the `molotov` entry).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct MolotovFire {
    /// Radius of the burst of flame on impact, metres.
    pub radius_m: f32,
    /// Seconds the flame pool lasts on bare ground.
    pub pool_s: f32,
}

/// Drawing budgets (the `draw` entry).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct FireDraw {
    /// Most burning cells that get flame particles (nearest first).
    pub flame_cells_max: usize,
    /// Most fire point lights (nearest first).
    pub lights_max: usize,
    /// Radius of the char mark left by a burnt cell, metres.
    pub decal_radius_m: f32,
    /// Lift of the char mark above the ground, metres.
    pub mark_lift_m: f32,
    /// Colour of the char mark, RGBA bytes.
    pub char_color: [u8; 4],
}

/// Every fire number.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct FireConfig {
    /// Side of one fire cell, metres.
    pub cell_m: f32,
    /// Half the width of a road: ground this close to a road is road (does not burn), metres.
    pub road_half_m: f32,
    /// Cells this close to the camp centre never ignite (the camp is kept clear), metres.
    pub camp_safe_m: f32,
    /// Only cells this close to the player are simulated; farther fires freeze.
    pub sim_radius_m: f32,
    /// Most cells burning at once (spread stops at this cap).
    pub max_burning: usize,
    /// Most char marks kept; the oldest are dropped first.
    pub max_burnt: usize,
    /// Intensity a cell starts with when fire jumps to it (0..1).
    pub ignite_intensity: f32,
    /// Base chance per second that a burning cell lights one neighbour (0..1 per second).
    pub spread_per_s: f32,
    /// Wind speed at which the wind effect is at full strength, m/s.
    pub wind_ref_mps: f32,
    /// Downwind boost: spread is multiplied by exp(k * strength * cos angle).
    pub wind_downwind_k: f32,
    /// Upwind slow-down: the same factor with a negative sign, using this k.
    pub wind_upwind_k: f32,
    /// Intensity gained per second while burning (0..1).
    pub rise_per_s: f32,
    /// Intensity lost per second in rain or when the ground is soaked.
    pub douse_per_s: f32,
    /// Wetness at which fire stops spreading and is put out.
    pub wet_out: f32,
    /// Share of spread lost at full wetness (0..1).
    pub wet_slow: f32,
    pub fuel: FuelTable,
    pub damage: FireDamage,
    /// Radius in which a frag grenade blast lights dry cells, metres.
    pub explosion_radius_m: f32,
    pub molotov: MolotovFire,
    pub draw: FireDraw,
}

impl FireConfig {
    /// Parses the JSON text and checks the ranges.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: FireConfig = serde_json::from_str(text).map_err(|e| format!("fire.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads `data/fire.json` from the repository.
    pub fn load() -> Result<Self, String> {
        let path = paths::repo_path("data/fire.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    fn validate(&self) -> Result<(), String> {
        let nums = [
            self.spread_per_s,
            self.wind_downwind_k,
            self.wind_upwind_k,
            self.rise_per_s,
            self.douse_per_s,
            self.wind_ref_mps,
            self.molotov.pool_s,
        ];
        let nums_ok = nums.iter().all(|v| v.is_finite() && *v >= 0.0);
        let unit_ok = [self.ignite_intensity, self.wet_out, self.wet_slow, self.damage.min_intensity]
            .iter()
            .all(|v| (0.0..=1.0).contains(v));
        let sizes_ok = self.explosion_radius_m >= 0.0 && self.cell_m > 0.0 && self.sim_radius_m > 0.0 && self.wind_ref_mps > 0.0
            && self.road_half_m >= 0.0 && self.camp_safe_m >= 0.0;
        let caps_ok = self.max_burning > 0 && self.max_burnt > 0 && self.draw.flame_cells_max > 0;
        let burn_ok = [self.fuel.grass, self.fuel.bush, self.fuel.wood]
            .iter()
            .all(|f| f.burnable && f.burn_s > 0.0);
        if !nums_ok || !unit_ok || !sizes_ok || !caps_ok || !burn_ok {
            return Err("fire.json: a number is out of range".into());
        }
        Ok(())
    }
}
