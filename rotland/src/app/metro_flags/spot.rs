
/// The twelve places `--metro=<spot>` can teleport to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetroSpot {
    /// Just inside the city's first avenue entrance, looking in.
    Edge,
    /// The middle of the city, looking along the nearest avenue.
    Core,
    /// On the jam, looking at the skyline.
    Highway,
    /// Beside the nearest town, looking at the city.
    TownView,
    /// High above the Core, looking down.
    Top,
    /// Inside the ground-floor lobby of the tower nearest the Core centre, facing its door.
    Lobby,
    /// On the nearest avenue ~60 m from the tallest landmark, looking up at its crown.
    Landmark,
    /// On the street 30 m from the fallen tower section, facing its middle.
    Fallen,
    /// On the nearest avenue 40 m from the leaning tower, looking up at its top.
    Leaning,
    /// On the nearest street 35 m from the burnt block centre, facing it.
    Burnt,
    /// 12 m before the first stacked-car wall on its street, facing it.
    Carwall,
    /// On the first rooftop camp, 6 m off the camp centre, looking across it.
    Camp,
    /// On an avenue 25 m ahead of an active street herd walking toward the camera (hour 10).
    Herd,
    /// 15 m from a body perch with pecking crows.
    Crows,
    /// Inside the startle radius (6 m) of a body perch so crows burst into the air.
    CrowsUp,
    /// 2 m in front of a Core army cache crate.
    Army,
    /// Core centre at hour 23 (night runners).
    Night,
    /// 35 m in front of the hospital ER canopy.
    Hospital,
    /// Inside the hospital reception hall looking toward the ward.
    HospitalIn,
    /// Front steps of the police station.
    Police,
    /// Inside the police station open office toward the cells.
    PoliceIn,
    /// Forecourt facing the fire station bays.
    Fire,
    /// Inside the fire station bay hall beside the fire truck.
    FireIn,
    /// 30 m outside the army line barrier looking at the breach and tank.
    Armyline,
    /// 60 m up pitched down over the whole army line.
    ArmylineTop,
    /// Inside a climbable tower lobby, 6 m in front of the open stair door.
    Climb,
    /// Mid-tower inside the stairwell, on flight A looking up.
    ClimbStairs,
    /// On the first stop-off floor, 3 m in from the shaft door.
    ClimbFloor,
    /// On the roof deck of the tallest non-landmark climb tower, looking toward the landmarks.
    ClimbRoof,
    /// On a roof with a plank bridge, 4 m back from the plank looking along it.
    RoofPlanks,
    /// On the street 14 m in front of a working brick fire escape.
    FireEscape,
    /// On the mast platform, 2 m from the radio console facing the hut.
    Radio,
    /// On the safe house roof at the travel point, facing the shack sign (unclaimed).
    SafeHouse,
    /// On the safe house roof beside the bed, facing it (claimed; the bed saves and rests).
    SafeHouseBed,
    /// On the safe house roof at the roof edge by the rope ladder deck (claimed, ladder down).
    SafeHouseClaimed,
    /// On the street at the rope ladder foot, camera looking up the back face (R44 fix).
    SafeHouseStreet,
    /// On the safe house roof beside the rope deck, camera looking down at the coil (R44 fix).
    SafeHouseEdge,
    /// On the park, 10 m from the centre on the far side from the pond, looking down at the pond.
    Park,
    /// 3 m past the pond edge in the wild park, facing the water.
    ParkPond,
    /// On the avenue 25 m out from the stadium north gate, facing the gate (daytime).
    Stadium,
    /// On the stadium pitch, 15 m from the centre, facing the relief camp.
    StadiumIn,
    /// On the avenue 12 m out from the stadium north gate at night, facing the gate.
    StadiumNight,
    /// On the rooftop camp roof, 6 m from the trader stall, facing the tents.
    RooftopCamp,
    /// Beside the rooftop trader (the rooftop Shop is opened by the test flag).
    RooftopTrader,
    /// On the stop floor of the first R44 rescue seed, facing the shaft door.
    RescueFloor,
    /// On the street 6 m in front of the centre subway kiosk, facing it (daytime, flashlight off).
    Subway,
    /// Inside the centre subway ticket hall, 6 m from the stair, facing the far wall (flashlight on).
    SubwayHall,
    /// On the centre subway platform, 10 m along from the stair foot, facing the train (flashlight on).
    SubwayPlatform,
    /// Inside the first car of the centre subway train, facing the car door (flashlight on).
    SubwayTrain,
    /// Inside the centre subway ticket hall at hour 23, flashlight off (pitch dark).
    SubwayDark,
    /// Inside the centre subway ticket hall, 0.6 m in front of the far hall wall, facing the stair
    /// (the wall pulls the third-person camera in close; the body is hidden). R47-03.
    WallBack,
    /// Inside the centre_west tunnel at path fraction 0.35, on the track side, facing west (flashlight on).
    Tunnel,
    /// In the centre_west tunnel 5 m before the service door, on the track bed, facing the door (flashlight on).
    TunnelDoor,
    /// In the centre_west tunnel 10 m before the wreck, on the track bed, facing the wreck (flashlight on).
    TunnelWreck,
    /// As `Tunnel`, at hour 23 with the flashlight off (pitch dark in the tunnel).
    TunnelDark,
    /// On the centre platform 12 m in from the platform end that opens into centre_west, facing the mouth.
    TunnelMouth,
}

impl MetroSpot {
    /// Parses a spot name (any case). None for an unknown name.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "edge" => Some(Self::Edge),
            "core" => Some(Self::Core),
            "highway" => Some(Self::Highway),
            "town_view" => Some(Self::TownView),
            "top" => Some(Self::Top),
            "lobby" => Some(Self::Lobby),
            "landmark" => Some(Self::Landmark),
            "fallen" => Some(Self::Fallen),
            "leaning" => Some(Self::Leaning),
            "burnt" => Some(Self::Burnt),
            "carwall" => Some(Self::Carwall),
            "camp" => Some(Self::Camp),
            "herd" => Some(Self::Herd),
            "crows" => Some(Self::Crows),
            "crows_up" => Some(Self::CrowsUp),
            "army" => Some(Self::Army),
            "night" => Some(Self::Night),
            "hospital" => Some(Self::Hospital),
            "hospital_in" => Some(Self::HospitalIn),
            "police" => Some(Self::Police),
            "police_in" => Some(Self::PoliceIn),
            "fire" => Some(Self::Fire),
            "fire_in" => Some(Self::FireIn),
            "armyline" => Some(Self::Armyline),
            "armyline_top" => Some(Self::ArmylineTop),
            "climb" => Some(Self::Climb),
            "climb_stairs" => Some(Self::ClimbStairs),
            "climb_floor" => Some(Self::ClimbFloor),
            "climb_roof" => Some(Self::ClimbRoof),
            "roof_planks" => Some(Self::RoofPlanks),
            "fire_escape" => Some(Self::FireEscape),
            "radio" => Some(Self::Radio),
            "safehouse" => Some(Self::SafeHouse),
            "safehouse_bed" => Some(Self::SafeHouseBed),
            "safehouse_claimed" => Some(Self::SafeHouseClaimed),
            "safehouse_street" => Some(Self::SafeHouseStreet),
            "safehouse_edge" => Some(Self::SafeHouseEdge),
            "rooftop_camp" => Some(Self::RooftopCamp),
            "rooftop_trader" => Some(Self::RooftopTrader),
            "rescue_floor" => Some(Self::RescueFloor),
            "park" => Some(Self::Park),
            "park_pond" => Some(Self::ParkPond),
            "stadium" => Some(Self::Stadium),
            "stadium_in" => Some(Self::StadiumIn),
            "stadium_night" => Some(Self::StadiumNight),
            "subway" => Some(Self::Subway),
            "subway_hall" => Some(Self::SubwayHall),
            "subway_platform" => Some(Self::SubwayPlatform),
            "subway_train" => Some(Self::SubwayTrain),
            "subway_dark" => Some(Self::SubwayDark),
            "wallback" => Some(Self::WallBack),
            "tunnel" => Some(Self::Tunnel),
            "tunnel_door" => Some(Self::TunnelDoor),
            "tunnel_wreck" => Some(Self::TunnelWreck),
            "tunnel_dark" => Some(Self::TunnelDark),
            "tunnel_mouth" => Some(Self::TunnelMouth),
            _ => None,
        }
    }
}
