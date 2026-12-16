//! Pure parsing of one rotctl line into a command (no game state here, so it is unit tested).

use super::cmd_shot::ShotOpts;

/// Where `tp` sends the player.
#[derive(Debug, Clone, PartialEq)]
pub enum TpTarget {
    /// Metres on the ground: x and z.
    Xz(f32, f32),
    /// A territory id from `data/region.json`.
    Territory(String),
    /// A town key or name.
    Town(String),
    /// The mine mouth (`data/mine.json` placement).
    Mine,
    /// The first metro station's street entrance.
    Metro,
}

/// What `get` reads.
#[derive(Debug, Clone, PartialEq)]
pub enum GetWhat {
    Player,
    Camera,
    /// An id from `near`.
    Entity(String),
}

/// What `set` changes.
#[derive(Debug, Clone, PartialEq)]
pub enum SetWhat {
    /// Health, clamped to 0..max; 0 is a knock-down.
    PlayerHealth(f32),
    /// Hour of day, 0 to 24.
    WorldTime(f32),
}

/// One parsed command line.
#[derive(Debug, Clone, PartialEq)]
pub enum Cmd {
    Help,
    /// Reads one game value (`get player`, `get camera`, `get entity <id>`).
    Get(GetWhat),
    /// Changes one game value (`set player.health <n>`, `set world.time <h>`).
    Set(SetWhat),
    /// Ground heights at (x, z): terrain and physics (`ground <x> <z>`).
    Ground(f32, f32),
    State,
    /// The last `n` WARN/ERROR log lines.
    Log(usize),
    Tp(TpTarget),
    /// Hour of day, 0 to 24.
    Time(f32),
    Give { item: String, count: u32 },
    /// Removes `count` of an item from the bag (makes room for a test).
    Drop { item: String, count: u32 },
    /// Places one base part (`floor`, `wall`, `wall_door`, `door`, ...) for free at the aimed spot; `on` and `off` toggle build mode.
    Build(String),
    /// Spawn `count` zombies near the player.
    SpawnZombie(u32),
    /// `bike`, `motorbike` or `horse`: mount it (a bike or horse is made when none is near).
    Ride(String),
    Dismount,
    /// Things within `r` metres (default 30), optionally only one `kind`: kind, id, distance, height.
    Near { radius: f32, kind: Option<String> },
    /// Teleports next to the thing with this id (ids come from `near`), facing it.
    Goto(String),
    /// Turns the player and camera to face an id from `near`, without moving.
    Face(String),
    /// Presses the use key for `frames` (0 = a tap) and reports the prompt the game showed.
    Act(u32),
    /// Hand bones against the grip, handlebar and rein targets, in cm.
    Pose,
    /// The HUD panels on the last frame: name, rect, overlaps and off-screen parts.
    Ui,
    /// The sweeper checks, run now.
    Checks,
    Equip(String),
    /// Moves the cursor to window pixel (x, y), the same space as `shot` pictures, and clicks it (left, or right when `right`).
    Click { x: f32, y: f32, right: bool },
    /// Every region territory: id, owner, population, food, defence, threat and focus, one line each.
    Region,
    /// Press one key; `frames` at 60 per second to hold it (0 = a tap).
    Press { key: String, frames: u32 },
    /// Walk one way for `seconds`: fwd, back, left or right.
    Move { dir: String, seconds: f32 },
    Cam,
    /// A picture: `ctl-<name>.png` in the save folder (default name `shot`).
    Shot(ShotOpts),
    /// Writes the game into the active save slot (what the pause menu's Quit does).
    Save,
    Quit,
}

/// Parses one line. `Err` holds the text after `ERR ` (for example `unknown: xyz (try help)`).
pub fn parse(line: &str) -> Result<Cmd, String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let Some((&first, rest)) = words.split_first() else {
        return Err("empty line (try help)".to_string());
    };
    match first {
        "help" => Ok(Cmd::Help),
        "state" => Ok(Cmd::State),
        "log" => Ok(Cmd::Log(opt_num(rest.first(), 10)?)),
        "tp" => parse_tp(rest),
        "get" => parse_get(rest),
        "set" => parse_set(rest),
        "ground" => match rest {
            [x, z] => Ok(Cmd::Ground(finite(x)?, finite(z)?)),
            _ => Err("usage: ground <x> <z>".to_string()),
        },
        "time" => {
            let hour = rest.first().ok_or("usage: time <hour>")?;
            Ok(Cmd::Time(hour.parse().map_err(|_| format!("bad hour: {hour}"))?))
        }
        "give" => {
            let item = rest.first().ok_or("usage: give <item> [n]")?;
            Ok(Cmd::Give { item: item.to_string(), count: opt_num(rest.get(1), 1)? })
        }
        "build" => {
            let part = rest.first().ok_or("usage: build <part>")?;
            Ok(Cmd::Build(part.to_string()))
        }
        "drop" => {
            let item = rest.first().ok_or("usage: drop <item> [n]")?;
            Ok(Cmd::Drop { item: item.to_string(), count: opt_num(rest.get(1), 1)? })
        }
        "spawn" => match rest {
            ["zombie", tail @ ..] => Ok(Cmd::SpawnZombie(opt_num(tail.first(), 1)?)),
            _ => Err("usage: spawn zombie [n]".to_string()),
        },
        "ride" => {
            let kind = rest.first().ok_or("usage: ride <bike|motorbike|horse|cart>")?;
            Ok(Cmd::Ride(kind.to_string()))
        }
        "dismount" => Ok(Cmd::Dismount),
        "near" => Ok(Cmd::Near { radius: opt_num(rest.first(), 30.0)?, kind: rest.get(1).map(|k| k.to_string()) }),
        "goto" => {
            let id = rest.first().ok_or("usage: goto <id> (ids come from near)")?;
            Ok(Cmd::Goto(id.to_string()))
        }
        "face" => {
            let id = rest.first().ok_or("usage: face <id> (ids come from near)")?;
            Ok(Cmd::Face(id.to_string()))
        }
        "act" => Ok(Cmd::Act(opt_num(rest.first(), 0)?)),
        "pose" => Ok(Cmd::Pose),
        "ui" => Ok(Cmd::Ui),
        "checks" => Ok(Cmd::Checks),
        "equip" => {
            let item = rest.first().ok_or("usage: equip <item>")?;
            Ok(Cmd::Equip(item.to_string()))
        }
        "press" => {
            let key = rest.first().ok_or("usage: press <key> [frames]")?;
            Ok(Cmd::Press { key: key.to_string(), frames: opt_num(rest.get(1), 0)? })
        }
        "move" => {
            let dir = rest.first().ok_or("usage: move <fwd|back|left|right> <seconds>")?;
            let seconds = match rest.get(1) {
                Some(s) => s.parse().map_err(|_| format!("bad seconds: {s}"))?,
                None => 1.0,
            };
            Ok(Cmd::Move { dir: dir.to_string(), seconds })
        }
        "click" => parse_click(rest),
        "region" => Ok(Cmd::Region),
        "cam" => Ok(Cmd::Cam),
        "shot" => Ok(Cmd::Shot(super::cmd_shot::parse_shot(rest)?)),
        "quit" => Ok(Cmd::Quit),
        "save" => Ok(Cmd::Save),
        other => Err(format!("unknown: {other} (try help)")),
    }
}

/// `get player | get camera | get entity <id>`.
fn parse_get(rest: &[&str]) -> Result<Cmd, String> {
    const VALID: &str = "valid keys: player, camera, entity <id>";
    match rest {
        ["player"] => Ok(Cmd::Get(GetWhat::Player)),
        ["camera"] => Ok(Cmd::Get(GetWhat::Camera)),
        // An id can hold a space (a tamed horse is `tamed:<name>`), so the words after `entity` are joined
        ["entity", id @ ..] if !id.is_empty() => Ok(Cmd::Get(GetWhat::Entity(id.join(" ")))),
        ["entity"] => Err("usage: get entity <id> (ids come from near)".to_string()),
        [key, ..] => Err(format!("unknown get key: {key} ({VALID})")),
        [] => Err(format!("usage: get <key> ({VALID})")),
    }
}

/// `set player.health <n> | set world.time <h>`.
fn parse_set(rest: &[&str]) -> Result<Cmd, String> {
    const VALID: &str = "valid keys: player.health, world.time";
    match rest {
        ["player.health", v] => Ok(Cmd::Set(SetWhat::PlayerHealth(finite(v)?))),
        ["world.time", v] => {
            let hour = finite(v)?;
            if (0.0..=24.0).contains(&hour) {
                Ok(Cmd::Set(SetWhat::WorldTime(hour)))
            } else {
                Err(format!("world.time must be 0 to 24 (got {v})"))
            }
        }
        [key, _] => Err(format!("unknown set key: {key} ({VALID})")),
        _ => Err(format!("usage: set <key> <value> ({VALID})")),
    }
}

/// A number word that is finite (not NaN or infinity).
fn finite(word: &str) -> Result<f32, String> {
    match word.parse::<f32>() {
        Ok(v) if v.is_finite() => Ok(v),
        _ => Err(format!("not a number: {word}")),
    }
}

fn parse_tp(rest: &[&str]) -> Result<Cmd, String> {
    const USAGE: &str = "usage: tp <x> <z> | tp territory <id> | tp town <id> | tp mine | tp metro";
    match rest {
        ["mine"] => Ok(Cmd::Tp(TpTarget::Mine)),
        ["metro"] => Ok(Cmd::Tp(TpTarget::Metro)),
        ["territory", id] => Ok(Cmd::Tp(TpTarget::Territory(id.to_string()))),
        ["town", id] => Ok(Cmd::Tp(TpTarget::Town(id.to_string()))),
        [x, z] => {
            let x: f32 = x.parse().map_err(|_| USAGE.to_string())?;
            let z: f32 = z.parse().map_err(|_| USAGE.to_string())?;
            Ok(Cmd::Tp(TpTarget::Xz(x, z)))
        }
        _ => Err(USAGE.to_string()),
    }
}

/// `click <x> <y> [lmb|rmb]`: window pixel x and y (as `shot` pictures); the button defaults to left.
fn parse_click(rest: &[&str]) -> Result<Cmd, String> {
    const USAGE: &str = "usage: click <x> <y> [lmb|rmb]";
    let [x, y, tail @ ..] = rest else { return Err(USAGE.to_string()) };
    let x: f32 = x.parse().map_err(|_| USAGE.to_string())?;
    let y: f32 = y.parse().map_err(|_| USAGE.to_string())?;
    let right = match tail {
        [] | ["lmb"] => false,
        ["rmb"] => true,
        _ => return Err(USAGE.to_string()),
    };
    Ok(Cmd::Click { x, y, right })
}

/// An optional count word: the default when absent, an error when it is not a number.
fn opt_num<T: std::str::FromStr>(word: Option<&&str>, default: T) -> Result<T, String> {
    match word {
        None => Ok(default),
        Some(w) => w.parse().map_err(|_| format!("not a number: {w}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_state_and_help() {
        assert_eq!(parse("state"), Ok(Cmd::State));
        assert_eq!(parse("  help  "), Ok(Cmd::Help));
    }

    #[test]
    fn parses_tp_forms() {
        assert_eq!(parse("tp 10 -3.5"), Ok(Cmd::Tp(TpTarget::Xz(10.0, -3.5))));
        assert_eq!(parse("tp territory camp"), Ok(Cmd::Tp(TpTarget::Territory("camp".into()))));
        assert_eq!(parse("tp town halden"), Ok(Cmd::Tp(TpTarget::Town("halden".into()))));
        assert_eq!(parse("tp mine"), Ok(Cmd::Tp(TpTarget::Mine)));
        assert!(parse("tp").is_err());
        assert!(parse("tp x y").is_err());
    }

    #[test]
    fn parses_counts_with_defaults() {
        assert_eq!(parse("log"), Ok(Cmd::Log(10)));
        assert_eq!(parse("log 3"), Ok(Cmd::Log(3)));
        assert_eq!(parse("give bandage"), Ok(Cmd::Give { item: "bandage".into(), count: 1 }));
        assert_eq!(parse("give bandage 4"), Ok(Cmd::Give { item: "bandage".into(), count: 4 }));
        assert_eq!(parse("drop bandage 2"), Ok(Cmd::Drop { item: "bandage".into(), count: 2 }));
        assert_eq!(parse("spawn zombie"), Ok(Cmd::SpawnZombie(1)));
        assert_eq!(parse("spawn zombie 5"), Ok(Cmd::SpawnZombie(5)));
        assert_eq!(parse("press E"), Ok(Cmd::Press { key: "E".into(), frames: 0 }));
        assert_eq!(parse("move fwd 2.5"), Ok(Cmd::Move { dir: "fwd".into(), seconds: 2.5 }));
        assert!(parse("log abc").is_err());
    }

    #[test]
    fn parses_ride_near_and_checks() {
        assert_eq!(parse("ride horse"), Ok(Cmd::Ride("horse".into())));
        assert_eq!(parse("ride motorbike"), Ok(Cmd::Ride("motorbike".into())));
        assert_eq!(parse("dismount"), Ok(Cmd::Dismount));
        assert_eq!(parse("near"), Ok(Cmd::Near { radius: 30.0, kind: None }));
        assert_eq!(parse("near 8.5"), Ok(Cmd::Near { radius: 8.5, kind: None }));
        assert_eq!(parse("near 30 door"), Ok(Cmd::Near { radius: 30.0, kind: Some("door".into()) }));
        assert_eq!(parse("goto door_12"), Ok(Cmd::Goto("door_12".into())));
        assert!(parse("goto").is_err());
        assert_eq!(parse("face zombie:7"), Ok(Cmd::Face("zombie:7".into())));
        assert!(parse("face").is_err());
        assert_eq!(parse("act"), Ok(Cmd::Act(0)));
        assert_eq!(parse("act 40"), Ok(Cmd::Act(40)));
        assert_eq!(parse("shot door"), Ok(Cmd::Shot(ShotOpts { name: Some("door".into()), ..Default::default() })));
        assert_eq!(parse("shot"), Ok(Cmd::Shot(ShotOpts::default())));
        assert_eq!(
            parse("shot crop 1 2 3 4 small"),
            Ok(Cmd::Shot(ShotOpts { name: None, small: true, crop: Some([1, 2, 3, 4]) }))
        );
        assert_eq!(parse("pose"), Ok(Cmd::Pose));
        assert_eq!(parse("ui"), Ok(Cmd::Ui));
        assert_eq!(parse("checks"), Ok(Cmd::Checks));
        assert!(parse("near far").is_err());
    }

    #[test]
    fn parses_click_region_and_metro() {
        assert_eq!(parse("click 960 540"), Ok(Cmd::Click { x: 960.0, y: 540.0, right: false }));
        assert_eq!(parse("click 10 20 rmb"), Ok(Cmd::Click { x: 10.0, y: 20.0, right: true }));
        assert!(parse("click 10").is_err());
        assert!(parse("click 10 20 mmb").is_err());
        assert_eq!(parse("region"), Ok(Cmd::Region));
        assert_eq!(parse("tp metro"), Ok(Cmd::Tp(TpTarget::Metro)));
    }

    #[test]
    fn parses_get_forms() {
        assert_eq!(parse("get player"), Ok(Cmd::Get(GetWhat::Player)));
        assert_eq!(parse("get camera"), Ok(Cmd::Get(GetWhat::Camera)));
        assert_eq!(parse("get entity zombie:12"), Ok(Cmd::Get(GetWhat::Entity("zombie:12".into()))));
        assert_eq!(parse("get entity wild:5"), Ok(Cmd::Get(GetWhat::Entity("wild:5".into()))));
        assert_eq!(parse("get entity tamed:Bay horse"), Ok(Cmd::Get(GetWhat::Entity("tamed:Bay horse".into()))));
        assert!(parse("get entity").is_err());
        assert!(parse("get").is_err());
        assert_eq!(parse("get food"), Err("unknown get key: food (valid keys: player, camera, entity <id>)".to_string()));
    }

    #[test]
    fn parses_set_forms() {
        assert_eq!(parse("set player.health 0"), Ok(Cmd::Set(SetWhat::PlayerHealth(0.0))));
        assert_eq!(parse("set player.health 55.5"), Ok(Cmd::Set(SetWhat::PlayerHealth(55.5))));
        assert_eq!(parse("set player.health -4"), Ok(Cmd::Set(SetWhat::PlayerHealth(-4.0))));
        assert_eq!(parse("set world.time 12"), Ok(Cmd::Set(SetWhat::WorldTime(12.0))));
        assert_eq!(parse("set world.time 24"), Ok(Cmd::Set(SetWhat::WorldTime(24.0))));
        assert!(parse("set world.time 25").is_err());
        assert!(parse("set world.time -1").is_err());
        assert!(parse("set player.health lots").is_err());
        assert!(parse("set player.health nan").is_err());
        assert!(parse("set player.health").is_err());
        assert_eq!(
            parse("set stamina 3"),
            Err("unknown set key: stamina (valid keys: player.health, world.time)".to_string())
        );
    }

    #[test]
    fn unknown_and_empty_are_errors() {
        assert_eq!(parse("xyz"), Err("unknown: xyz (try help)".to_string()));
        assert!(parse("").is_err());
        assert!(parse("spawn dog").is_err());
    }
}
