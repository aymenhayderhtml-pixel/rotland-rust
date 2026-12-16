use super::{
    CampHudInfo, CompassPinHudInfo, DamageIndicator, DogHudInfo, DownedHudInfo, HeldKind,
    HordeIndicator, HudNotification, PickupPopup, VehicleHudInfo, VitalsTrailState,
    WaypointHudInfo, WeightHudInfo,
};

/// One slot in the player hotbar (1..6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HotbarSlot {
    pub label: String,
    pub count: u32,
    pub selected: bool,
}

/// Dynamic key binding labels used by the HUD.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyLabels {
    /// Attack key name for weapon bash prompt ("Out of ammo: bash [{attack}]"). Defaults to "LMB".
    pub attack: String,
    /// Formatted key help bar string shown in bottom-right corner.
    pub key_help: Option<String>,
}

impl Default for KeyLabels {
    fn default() -> Self {
        Self {
            attack: "LMB".to_string(),
            key_help: Some(
                "[Tab] Bag   [L] Skills   [J] Jobs   [M] Map   [E] Use   [Esc] Menu".to_string(),
            ),
        }
    }
}

/// The entire HUD state passed in from the game rules each frame.
#[derive(Debug, Clone)]
pub struct HudState {
    pub health: f32,
    pub max_health: f32,
    pub stamina: f32,
    pub max_stamina: f32,
    pub hour: f32,
    pub day: u32,
    /// V10 W1: season name shown next to the clock; `None` hides it.
    pub season: Option<String>,
    pub heading_yaw: f32,
    pub hotbar: Vec<HotbarSlot>,
    pub ammo: Option<(u32, u32)>,
    pub fps: f32,
    /// Food and water bars: fill 0..1 and whether it is low (the bar pulses red).
    pub food: Option<(f32, bool)>,
    pub water: Option<(f32, bool)>,
    /// V10 W8 S7: fatigue 0..1 (None hides the bar).
    pub fatigue: Option<f32>,
    /// Body warmth bar (R32-05); `None` hides it.
    pub warmth: Option<super::warmth::WarmthHudInfo>,
    pub message: Option<String>,
    pub dead: bool,

    // --- R10-04 extensions ---
    /// Kind of weapon or item held in hand (determines crosshair visibility, #4).
    pub held: HeldKind,
    /// Pet dog health and status strip, if the player owns an alive dog.
    pub dog: Option<DogHudInfo>,
    /// Trust bar of the wild horse near the player (R51-06b).
    pub horse_trust: Option<super::horse::HorseTrustHudInfo>,
    /// The tamed horse's strip, bottom left (R51-06b).
    pub tamed_horse: Option<super::horse::TamedHorseHudInfo>,
    /// Whether the player is currently inside a settlement safe zone.
    pub in_safe_zone: bool,
    /// "Entering: <region>" banner (R31-05).
    pub region_banner: Option<super::region_banner::RegionBannerInfo>,
    /// v3.1 J3: the hub is open, so the compass strip is not drawn over its tab bar.
    pub hub_open: bool,
    /// Compass camp indicator (bearing angle and distance).
    pub camp: Option<CampHudInfo>,
    /// Compass waypoint diamond indicator.
    pub waypoint: Option<WaypointHudInfo>,
    /// Custom map pins shown on the compass bar with distance.
    pub pins: Vec<CompassPinHudInfo>,
    /// Whether rifle scope overlay is active (hides normal crosshair).
    pub scoped: bool,
    /// Dynamic key bindings for HUD prompts and key help bar (#18 UI-002).
    pub key_labels: KeyLabels,
    /// Optional explicit item IDs for hotbar slots, matching `assets/icons/<id>.png`.
    pub hotbar_item_ids: Option<Vec<Option<String>>>,
    /// Optional weapon condition fractions (`0.0..=1.0`) for hotbar slots.
    pub hotbar_conditions: Option<Vec<Option<f32>>>,
    /// Driving dashboard data; hidden the moment the player leaves the car.
    pub vehicle: Option<VehicleHudInfo>,
    /// Motor boat fuel and hull readout; shown only while seated in the motor boat (R50-06b2).
    pub motor_boat: Option<super::boat_motor::MotorHudInfo>,

    // --- R16-09 HUD Polish extensions ---
    /// Active damage direction indicators.
    pub damage_indicators: Option<Vec<DamageIndicator>>,
    /// Active item pickup popups stacked on the right.
    pub pickup_popups: Option<Vec<PickupPopup>>,
    /// Event notifications queue displayed top-center under compass.
    pub notifications: Option<Vec<HudNotification>>,
    /// Smooth recent damage trails for health, stamina, and needs.
    pub vitals_trail: Option<VitalsTrailState>,
    /// Player world position for relative directional effects.
    pub player_pos: Option<glam::Vec3>,
    /// Screen-edge arrows pointing toward near hordes.
    pub horde_indicators: Option<Vec<HordeIndicator>>,
    /// Knocked-down bleed-out and revive indicator; `None` while standing.
    pub downed: Option<DownedHudInfo>,
    /// Active medical boosts and night-vision battery (R41-09).
    pub boosts: Option<super::boosts::BoostsHudInfo>,
    /// V10 S4: comfort at camp and the Rested buff timer; `None` hides it.
    pub comfort: Option<super::comfort::ComfortHudInfo>,
    /// Active medical conditions (bleeding, fracture, infection, food poisoning).
    pub medical: Option<super::medical::MedicalHudInfo>,
    /// R80: clear HUD warning while a wandering mega-herd is near.
    pub mega_herd_warning: Option<String>,
    /// V10 W6 W5: the curveball world-event banner when one starts.
    pub world_event: Option<super::world_event::WorldEventBannerInfo>,
    /// V10 C1: visibility eye and noise rings; `None` hides them.
    pub stealth: Option<super::stealth::StealthHudInfo>,
    /// V10 S5: carry weight while over the limit; `None` hides it.
    pub weight: Option<WeightHudInfo>,
    /// V10 W6 Z6: night chase level and heat bar; `None` by day.
    pub chase_meter: Option<super::chase_meter::ChaseMeterInfo>,
}

impl Default for HudState {
    fn default() -> Self {
        Self {
            health: 100.0,
            max_health: 100.0,
            stamina: 100.0,
            max_stamina: 100.0,
            hour: 12.0,
            day: 1,
            season: None,
            heading_yaw: 0.0,
            hotbar: Vec::new(),
            ammo: None,
            fps: 60.0,
            food: None,
            water: None,
            fatigue: None,
            warmth: None,
            message: None,
            dead: false,
            held: HeldKind::None,
            dog: None,
            horse_trust: None,
            tamed_horse: None,
            in_safe_zone: false,
            region_banner: None,
            hub_open: false,
            camp: None,
            waypoint: None,
            pins: Vec::new(),
            scoped: false,
            key_labels: KeyLabels::default(),
            motor_boat: None,
            hotbar_item_ids: None,
            hotbar_conditions: None,
            vehicle: None,
            damage_indicators: None,
            pickup_popups: None,
            notifications: None,
            vitals_trail: None,
            player_pos: None,
            horde_indicators: None,
            downed: None,
            boosts: None,
            comfort: None,
            medical: None,
            mega_herd_warning: None,
            world_event: None,
            stealth: None,
            weight: None,
            chase_meter: None,
        }
    }
}
