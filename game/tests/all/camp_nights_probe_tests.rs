use glam::Vec3;
use paths::repo_path;
use game::camp_nights::{
    to_world, AttackerOrder, CampNightEvent, CampNightInput, CampNights, CampNightsConfig,
    NightKind, NightZombie,
};

/// Attacker state in the pure sim, mirroring the real brain: Wander takes a BangAt order, Walk
/// reaches the wall, Bang lasts `bangSeconds`, then Wander again (`frame_camp_nights` re-orders
/// only Idle, Wander and Eat).
#[derive(Clone, Copy, Debug, PartialEq)]
enum SimState {
    Wander,
    Walk(f32),
    Bang(f32),
}

#[derive(Clone, Copy, Debug)]
struct SimZombie {
    id: u64,
    state: SimState,
    banged: bool,
}

/// Totals from one simulated night.
#[derive(Debug, Default)]
struct NightSimRun {
    lost: f32,
    breached: bool,
    reorders: usize,
    attack_over: bool,
}

const SIM_DT: f32 = 1.0 / 60.0;
const SIM_WALK_SEC: f32 = 2.0; // test: time from the spawn to the wall spot (not a game number)

/// `bangSeconds` from `data/zombies.json` (`behaviour` block).
fn sim_bang_seconds() -> f32 {
    let text = std::fs::read_to_string(repo_path("data/zombies.json")).expect("data/zombies.json");
    let v: serde_json::Value = serde_json::from_str(&text).expect("zombies.json parses");
    v["behaviour"]["bangSeconds"].as_f64().expect("behaviour.bangSeconds") as f32
}

/// Runs `secs` seconds from 20:00 on `day` with `walkers` walkers spawned 2 m outside the north wall
/// (no guard kills). The wall is level 1 with `wall_hp` HP (updated in place). `nights` keeps its state
/// across calls, so a second call is the next night.
fn sim_night(nights: &mut CampNights, day: i32, walkers: u64, wall_hp: &mut f32, secs: f32) -> NightSimRun {
    let bang = sim_bang_seconds();
    let spot = to_world(Vec3::ZERO, 0.0, 0.0, -22.0);
    let mut zombies: Vec<SimZombie> = Vec::new();
    let mut run = NightSimRun::default();
    let (mut hour, mut t) = (20.0_f32, 0.0_f32);
    while t < secs {
        let view: Vec<NightZombie<'_>> = zombies
            .iter()
            .map(|z| NightZombie {
                id: z.id,
                kind: "walker",
                position: spot,
                banging: matches!(z.state, SimState::Bang(_)),
            })
            .collect();
        let input = CampNightInput {
            dt: SIM_DT,
            day,
            hour: hour % 24.0,
            camp_center: Vec3::ZERO,
            camp_yaw: 0.0,
            wall_radius: 20.0,
            player: Vec3::ZERO,
            walls_level: 1,
            wall_hp: *wall_hp,
            wall_hp_max: 500.0,
            zombies: &view,
        };
        let out = nights.tick(input);
        for ev in &out.events {
            match ev {
                CampNightEvent::SpawnAttack { .. } => {
                    zombies = (1..=walkers)
                        .map(|id| SimZombie { id, state: SimState::Wander, banged: false })
                        .collect();
                    nights.set_attackers((1..=walkers).collect());
                }
                CampNightEvent::WallsBreached => run.breached = true,
                CampNightEvent::AttackOver { .. } => run.attack_over = true,
                _ => {}
            }
        }
        let hit = out.wall_damage.min(*wall_hp);
        *wall_hp -= hit;
        run.lost += hit;
        for (id, order) in &out.orders {
            if let AttackerOrder::BangAt(_) = order
                && let Some(z) = zombies.iter_mut().find(|z| z.id == *id)
                && z.state == SimState::Wander
            {
                if z.banged {
                    run.reorders += 1;
                }
                z.state = SimState::Walk(0.0);
            }
        }
        for z in &mut zombies {
            z.state = match z.state {
                SimState::Walk(w) if w + SIM_DT >= SIM_WALK_SEC => {
                    z.banged = true;
                    SimState::Bang(bang)
                }
                SimState::Walk(w) => SimState::Walk(w + SIM_DT),
                SimState::Bang(b) if b - SIM_DT <= 0.0 => SimState::Wander,
                SimState::Bang(b) => SimState::Bang(b - SIM_DT),
                SimState::Wander => SimState::Wander,
            };
        }
        t += SIM_DT;
        hour += SIM_DT / 3600.0;
    }
    run
}

fn night_probe_nights(cfg: CampNightsConfig, test_mode: bool) -> CampNights {
    let mut nights = CampNights::new(cfg);
    nights.set_test_mode(test_mode);
    nights.force_tonight(NightKind::Probe, 1, 20.0);
    nights
}

#[test]
fn night_probe_six_walkers_bang_once_real_data() {
    let cfg = CampNightsConfig::from_repo().expect("data/camp_nights.json must load");
    assert!(cfg.probe_bangs_once, "probeBangsOnce is on in data");
    let mut nights = night_probe_nights(cfg, false);
    let mut wall_hp = 500.0_f32;
    let run = sim_night(&mut nights, 1, 6, &mut wall_hp, 120.0);
    println!("night_probe one probe, 6 walkers, no guards: HP lost {:.2} of 500, reorders {}", run.lost, run.reorders);
    // 6 walkers x 20 s Bang x 1.0 HP/s (walker) = 120 HP, the walk-in time does no damage.
    assert!((run.lost - 120.0).abs() < 0.5, "one bang each = about 120 HP, got {}", run.lost);
    assert!(!run.breached, "a probe never breaches the level-1 wall");
    assert_eq!(run.reorders, 0, "no attacker is ordered back to the wall after its bang");
    assert!(run.attack_over, "the probe ends once every attacker has finished its bang");
    assert_eq!(nights.attack_kind(), None);
}

#[test]
fn night_probe_siege_still_reorders() {
    let cfg = CampNightsConfig::from_repo().expect("data/camp_nights.json must load");
    let mut nights = CampNights::new(cfg);
    nights.force_tonight(NightKind::Siege, 1, 20.0);
    let mut wall_hp = 500.0_f32;
    let run = sim_night(&mut nights, 1, 6, &mut wall_hp, 120.0);
    assert!(run.reorders >= 6, "every siege attacker bangs again after its first bang, got {}", run.reorders);
    assert!(run.lost > 240.0, "a siege keeps banging: two bangs each at least, got {}", run.lost);
}

#[test]
fn night_probe_second_night_bangs_again() {
    let cfg = CampNightsConfig::from_repo().expect("data/camp_nights.json must load");
    let mut nights = CampNights::new(cfg);
    let mut wall_hp = 500.0_f32;
    let first = sim_night(&mut nights, 1, 6, &mut wall_hp, 120.0);
    let second = sim_night(&mut nights, 2, 6, &mut wall_hp, 120.0);
    assert!((first.lost - 120.0).abs() < 0.5, "night 1 probe about 120 HP, got {}", first.lost);
    assert!((second.lost - 120.0).abs() < 0.5, "night 2 probe bangs again (memory cleared), got {}", second.lost);
    assert_eq!(second.reorders, 0);
    assert!(!second.breached);
    assert!((wall_hp - 260.0).abs() < 1.0, "500 - 2 x 120, got {wall_hp}");
}

#[test]
fn night_probe_switch_off_restores_repeat_banging() {
    let mut cfg = CampNightsConfig::from_repo().expect("data/camp_nights.json must load");
    cfg.probe_bangs_once = false;
    let mut nights = night_probe_nights(cfg, false);
    let mut wall_hp = 500.0_f32;
    let run = sim_night(&mut nights, 1, 6, &mut wall_hp, 120.0);
    assert!(run.reorders >= 6, "switch off: probe attackers re-order like a siege, got {}", run.reorders);
    assert!(run.lost > 240.0, "switch off: probe keeps banging, got {}", run.lost);
}

#[test]
fn night_probe_test_run_keeps_real_damage() {
    let cfg = CampNightsConfig::from_repo().expect("data/camp_nights.json must load");
    assert_eq!(cfg.test_mode.probe_wall_damage_mult, 1.0);
    assert_eq!(cfg.test_mode.wall_damage_mult, 10.0);
    let mut nights = night_probe_nights(cfg, true);
    let mut wall_hp = 500.0_f32;
    let run = sim_night(&mut nights, 1, 6, &mut wall_hp, 60.0);
    assert!((run.lost - 120.0).abs() < 0.5, "test-run probe keeps real damage (x1), got {}", run.lost);
}

#[test]
fn night_probe_bangs_once_defaults_on_for_old_config() {
    let cfg = CampNightsConfig::from_json("{}").expect("empty config parses");
    assert!(cfg.probe_bangs_once, "a config without the key gets the default (on)");
}
