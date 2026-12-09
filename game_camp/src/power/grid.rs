//! The power grid: sources, poles, consumers and the energy balance.
//!
//! A source (generator with fuel, solar panel by day, charged battery) powers every
//! pole chained within `wireRangeM` of it, and a consumer within that same range of a
//! powered conductor runs. The battery is the buffer: spare watts charge it, a shortfall
//! drains it. All numbers come from `data/power.json`.

use std::collections::HashMap;

use glam::Vec3;

use super::config::PowerConfigData;

/// What one placed power part does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PowerKind {
    Generator,
    Solar,
    Battery,
    Pole,
    Floodlight,
}

impl PowerKind {
    /// Reads a role name from `data/power.json` `parts`.
    pub fn from_role(role: &str) -> Option<Self> {
        match role {
            "generator" => Some(Self::Generator),
            "solar" => Some(Self::Solar),
            "battery" => Some(Self::Battery),
            "pole" => Some(Self::Pole),
            "floodlight" => Some(Self::Floodlight),
            _ => None,
        }
    }

    /// A part that makes energy (the battery only while charged).
    pub fn is_source(self) -> bool {
        matches!(self, Self::Generator | Self::Solar | Self::Battery)
    }

    /// A part that spends energy.
    pub fn is_consumer(self) -> bool {
        matches!(self, Self::Floodlight)
    }

    /// Carries power on to other parts: sources and poles do, consumers only take.
    pub fn conducts(self) -> bool {
        self.is_source() || matches!(self, Self::Pole)
    }
}

/// One placed power part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PowerNode {
    pub id: u32,
    pub kind: PowerKind,
    pub pos: Vec3,
}

impl PowerNode {
    pub fn new(id: u32, kind: PowerKind, pos: Vec3) -> Self {
        Self { id, kind, pos }
    }
}

/// What the base remembers between frames: fuel left per generator and battery charge.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PowerState {
    /// Seconds of fuel left, keyed by generator part id.
    pub fuel_seconds: HashMap<u32, f32>,
    /// Stored energy in watt-seconds.
    pub battery: f32,
}

/// One frame's power result (for the HUD and the floodlights).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PowerFrame {
    /// Consumer part ids that are lit, cheapest order (by id).
    pub powered: Vec<u32>,
    /// Generator + solar watts made this frame.
    pub input_w: f32,
    /// Watts the powered consumers draw.
    pub output_w: f32,
    /// Positive when the battery charged, negative when it drained.
    pub battery_flow_w: f32,
    /// Battery charge after the frame.
    pub battery_charge: f32,
    /// Generators that ran out of fuel this frame.
    pub dry_generators: Vec<u32>,
    /// Watts wanted by reachable consumers but not made.
    pub deficit_w: f32,
}

/// Flat (XZ) distance: wire length is measured on the ground.
pub fn wire_distance(a: Vec3, b: Vec3) -> f32 {
    (a.x - b.x).hypot(a.z - b.z)
}

/// The power one frame: which consumers run, what the sources make, what the battery does.
/// `day_factor` is 0 at night and 1 at noon; floodlights only run at night.
pub fn step(
    nodes: &[PowerNode],
    state: &mut PowerState,
    cfg: &PowerConfigData,
    is_night: bool,
    day_factor: f32,
    dt: f32,
) -> PowerFrame {
    let mut frame = PowerFrame::default();
    let dt = dt.max(0.0);
    let day = day_factor.clamp(0.0, 1.0);

    // 1. Live conductors: a source that can make energy now, then poles chained from them.
    let mut live: Vec<bool> = nodes
        .iter()
        .map(|n| match n.kind {
            PowerKind::Generator => state.fuel_seconds.get(&n.id).copied().unwrap_or(0.0) > 0.0,
            PowerKind::Solar => day >= cfg.solar.min_day_factor && cfg.solar.output > 0.0,
            PowerKind::Battery => state.battery > 0.0,
            _ => false,
        })
        .collect();
    loop {
        let mut changed = false;
        for (i, pole) in nodes.iter().enumerate() {
            if pole.kind != PowerKind::Pole || live[i] {
                continue;
            }
            let near = nodes.iter().enumerate().any(|(j, other)| {
                live[j] && other.kind.conducts() && wire_distance(pole.pos, other.pos) <= cfg.wire_range_m
            });
            if near {
                live[i] = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    // 2. Consumers in reach of a live conductor (floodlights only run at night).
    let mut in_reach: Vec<u32> = Vec::new();
    if is_night {
        for n in nodes.iter().filter(|n| n.kind.is_consumer()) {
            let near = nodes.iter().enumerate().any(|(j, c)| {
                live[j] && c.kind.conducts() && wire_distance(n.pos, c.pos) <= cfg.wire_range_m
            });
            if near {
                in_reach.push(n.id);
            }
        }
        in_reach.sort_unstable();
    }

    // 3. What the sources make, and how much of the battery can help this frame.
    let mut solar_w = 0.0;
    let mut generator_w = 0.0;
    for (i, n) in nodes.iter().enumerate() {
        if !live[i] {
            continue;
        }
        match n.kind {
            PowerKind::Solar => solar_w += cfg.solar.output * day,
            PowerKind::Generator => generator_w += cfg.generator.output,
            _ => {}
        }
    }
    // A battery bank joins the grid when it is wired to a live source or pole (it can charge from empty).
    let has_battery = nodes.iter().enumerate().any(|(i, n)| {
        n.kind == PowerKind::Battery
            && (live[i]
                || nodes.iter().enumerate().any(|(j, c)| {
                    live[j] && c.kind.conducts() && wire_distance(n.pos, c.pos) <= cfg.wire_range_m
                }))
    });
    let battery_room_w = if dt > 0.0 && has_battery {
        (state.battery / dt).min(cfg.battery.discharge_rate)
    } else {
        0.0
    };
    let budget = solar_w + generator_w + battery_room_w;

    // 4. Run consumers while the budget lasts, in a stable order.
    let mut used = 0.0;
    for id in &in_reach {
        if used + cfg.floodlight.draw <= budget + 1e-3 {
            frame.powered.push(*id);
            used += cfg.floodlight.draw;
        }
    }
    frame.input_w = solar_w + generator_w;
    frame.output_w = used;
    frame.deficit_w = (in_reach.len() as f32 * cfg.floodlight.draw - used).max(0.0);

    // 5. Battery: charge from the spare watts, drain on a shortfall (only with a battery bank placed).
    let surplus = frame.input_w - used;
    let battery_before = state.battery;
    if dt > 0.0 && has_battery {
        if surplus > 0.0 {
            let charge = (surplus * dt).min(cfg.battery.charge_rate * dt);
            let before = state.battery;
            state.battery = (state.battery + charge).min(cfg.battery.capacity);
            frame.battery_flow_w = (state.battery - before) / dt;
        } else if surplus < 0.0 {
            let drain = (-surplus * dt).min(cfg.battery.discharge_rate * dt).min(state.battery);
            state.battery -= drain;
            frame.battery_flow_w = -(drain / dt);
        }
    }

    // 6. Fuel burns only when the generator's watts went somewhere: the load or a charging battery.
    let charging = has_battery && surplus > 0.0 && battery_before < cfg.battery.capacity - 1e-3;
    if dt > 0.0 && generator_w > 0.0 && (used > solar_w + 1e-3 || charging) {
        for n in nodes.iter().filter(|n| n.kind == PowerKind::Generator) {
            let Some(left) = state.fuel_seconds.get_mut(&n.id) else {
                continue;
            };
            if *left <= 0.0 {
                continue;
            }
            *left = (*left - dt).max(0.0);
            if *left <= 0.0 {
                frame.dry_generators.push(n.id);
            }
        }
    }
    frame.battery_charge = state.battery;
    frame
}

/// The powered floodlights that are drawn, capped by `maxFloodlights` (dynamic light budget).
pub fn lit_floodlights(powered: &[u32], cfg: &PowerConfigData) -> Vec<u32> {
    powered.iter().copied().take(cfg.max_floodlights).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: u32, kind: PowerKind, x: f32) -> PowerNode {
        PowerNode::new(id, kind, Vec3::new(x, 0.0, 0.0))
    }

    fn cfg() -> PowerConfigData {
        PowerConfigData::default()
    }

    #[test]
    fn generator_runs_a_near_floodlight_at_night() {
        let mut state = PowerState::default();
        state.fuel_seconds.insert(1, 10.0);
        let nodes = [
            node(1, PowerKind::Generator, 0.0),
            node(2, PowerKind::Floodlight, 5.0),
            node(3, PowerKind::Battery, 2.0),
        ];
        let frame = step(&nodes, &mut state, &cfg(), true, 0.0, 1.0);
        assert_eq!(frame.powered, vec![2]);
        assert_eq!(frame.output_w, 60.0);
        assert_eq!(frame.input_w, 120.0);
        assert!(frame.battery_flow_w > 0.0, "spare watts charge the battery");
    }

    #[test]
    fn floodlights_are_off_by_day() {
        let mut state = PowerState::default();
        state.fuel_seconds.insert(1, 10.0);
        let nodes = [node(1, PowerKind::Generator, 0.0), node(2, PowerKind::Floodlight, 5.0)];
        let frame = step(&nodes, &mut state, &cfg(), false, 1.0, 1.0);
        assert!(frame.powered.is_empty());
        assert_eq!(frame.output_w, 0.0);
    }

    #[test]
    fn wire_range_is_12_m_and_poles_extend_it() {
        let c = cfg();
        let mut state = PowerState::default();
        state.fuel_seconds.insert(1, 10.0);
        // 20 m from the generator: too far without a pole.
        let far = [node(1, PowerKind::Generator, 0.0), node(2, PowerKind::Floodlight, 20.0)];
        assert!(step(&far, &mut state, &c, true, 0.0, 1.0).powered.is_empty());
        // A pole at 10 m bridges the two 12 m hops.
        let bridged = [
            node(1, PowerKind::Generator, 0.0),
            node(3, PowerKind::Pole, 10.0),
            node(2, PowerKind::Floodlight, 20.0),
        ];
        assert_eq!(step(&bridged, &mut state, &c, true, 0.0, 1.0).powered, vec![2]);
        // A pole 13 m away is out of wire range.
        let too_far_pole = [
            node(1, PowerKind::Generator, 0.0),
            node(3, PowerKind::Pole, 13.0),
            node(2, PowerKind::Floodlight, 20.0),
        ];
        assert!(step(&too_far_pole, &mut state, &c, true, 0.0, 1.0).powered.is_empty());
    }

    #[test]
    fn solar_only_makes_power_by_day() {
        let c = cfg();
        let mut state = PowerState::default();
        let nodes = [node(1, PowerKind::Solar, 0.0), node(2, PowerKind::Floodlight, 5.0)];
        let day = step(&nodes, &mut state, &c, false, 1.0, 1.0);
        assert!(day.input_w > 0.0, "the panel makes watts by day");
        let night = step(&nodes, &mut state, &c, true, 0.0, 1.0);
        assert_eq!(night.input_w, 0.0, "no sun at night");
        assert!(night.powered.is_empty());
    }

    #[test]
    fn battery_runs_a_light_then_drains() {
        let c = cfg();
        let mut state = PowerState { battery: c.battery.capacity, ..Default::default() };
        let nodes = [node(1, PowerKind::Battery, 0.0), node(2, PowerKind::Floodlight, 5.0)];
        let frame = step(&nodes, &mut state, &c, true, 0.0, 1.0);
        assert_eq!(frame.powered, vec![2]);
        assert!(state.battery < c.battery.capacity, "the battery paid for the light");
        assert!(frame.battery_flow_w < 0.0);
        // An empty battery powers nothing.
        state.battery = 0.0;
        assert!(step(&nodes, &mut state, &c, true, 0.0, 1.0).powered.is_empty());
    }

    #[test]
    fn generator_burns_fuel_and_reports_when_dry() {
        let c = cfg();
        let mut state = PowerState::default();
        state.fuel_seconds.insert(1, 1.0);
        let nodes = [node(1, PowerKind::Generator, 0.0), node(2, PowerKind::Floodlight, 5.0)];
        let first = step(&nodes, &mut state, &c, true, 0.0, 0.6);
        assert!(first.dry_generators.is_empty());
        assert!((state.fuel_seconds[&1] - 0.4).abs() < 1e-4);
        let second = step(&nodes, &mut state, &c, true, 0.0, 0.6);
        assert_eq!(second.dry_generators, vec![1]);
        assert!(state.fuel_seconds[&1] <= 0.0);
        // No fuel: no power.
        assert!(step(&nodes, &mut state, &c, true, 0.0, 0.6).powered.is_empty());
    }

    #[test]
    fn full_battery_and_no_load_do_not_burn_fuel() {
        let c = cfg();
        let mut state = PowerState {
            battery: c.battery.capacity,
            fuel_seconds: [(1, 10.0)].into_iter().collect(),
        };
        let nodes = [node(1, PowerKind::Generator, 0.0), node(2, PowerKind::Battery, 2.0)];
        step(&nodes, &mut state, &c, true, 0.0, 1.0);
        assert_eq!(state.fuel_seconds[&1], 10.0, "no load and a full battery: nothing to burn for");
    }

    #[test]
    fn light_cap_keeps_the_dynamic_light_budget() {
        let c = cfg();
        let powered: Vec<u32> = (1..=10).collect();
        let lit = lit_floodlights(&powered, &c);
        assert_eq!(lit.len(), c.max_floodlights);
        assert_eq!(lit, (1..=4).collect::<Vec<u32>>());
    }

    #[test]
    fn over_budget_lights_report_a_deficit() {
        let c = cfg();
        let mut state = PowerState::default();
        state.fuel_seconds.insert(1, 10.0);
        // One generator (120 W) can run two 60 W lights, not three.
        let nodes = [
            node(1, PowerKind::Generator, 0.0),
            node(2, PowerKind::Floodlight, 3.0),
            node(3, PowerKind::Floodlight, 4.0),
            node(4, PowerKind::Floodlight, 5.0),
        ];
        let frame = step(&nodes, &mut state, &c, true, 0.0, 1.0);
        assert_eq!(frame.powered, vec![2, 3]);
        assert!(frame.deficit_w > 0.0);
    }
}
