//! The dispatcher: one parsed command goes to one function (one file per group) and gives one reply.

use super::cmd_act;
use super::cmd_get;
use super::cmd_check;
use super::cmd_click;
use super::cmd_region;
use super::cmd_set;
use super::cmd_face;
use super::cmd_goto;
use super::cmd_move;
use super::cmd_mount;
use super::cmd_near;
use super::cmd_pose;
use super::cmd_ui;
use super::cmd_state;
use super::cmd_world;
use super::parse::{self, Cmd, GetWhat, SetWhat};
use crate::app::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};

/// Everything a command may read or change, borrowed from the game for one frame.
pub struct Ctx<'a> {
    pub session: &'a mut SessionState,
    pub render: &'a mut RenderState,
    pub world: &'a mut WorldState,
    pub actors: &'a mut ActorsState,
    pub play: &'a mut PlaySide,
    pub ui: &'a mut UiState,
}

const HELP: &str = "OK commands: state | log [n] | tp <x> <z> | tp territory <id> | tp town <id> | tp mine | time <hour> \
| give <item> [n] | drop <item> [n] | build <part|on|off> | spawn zombie [n] | ride <bike|motorbike|horse|cart> | dismount | equip <item> \
| press <key> [frames] | move <fwd|back|left|right> <s> | near [r] [kind] | goto <id> | face <id> | act [frames] \
| pose | ui | checks | click <x> <y> [lmb|rmb] | region | cam | shot [name] [small] [crop x y w h] | save | quit \
| get <player|camera|entity <id>> | ground <x> <z> | set <player.health|world.time> <n>";

/// Runs one line and returns the reply (`OK ...` or `ERR ...`), without a newline.
pub fn run(line: &str, ctx: &mut Ctx) -> String {
    let cmd = match parse::parse(line) {
        Ok(cmd) => cmd,
        Err(e) => return format!("ERR {e}"),
    };
    match cmd {
        Cmd::Help => HELP.to_string(),
        Cmd::Get(what) => match what {
            GetWhat::Player => cmd_get::player(ctx),
            GetWhat::Camera => cmd_get::camera(ctx),
            GetWhat::Entity(id) => cmd_get::entity(ctx, &id),
        },
        Cmd::Ground(x, z) => cmd_get::ground(ctx, x, z),
        Cmd::Set(what) => match what {
            SetWhat::PlayerHealth(v) => cmd_set::player_health(ctx, v),
            SetWhat::WorldTime(h) => cmd_set::world_time(ctx, h),
        },
        Cmd::State => cmd_state::state(ctx),
        Cmd::Log(n) => cmd_state::log(n),
        Cmd::Cam => cmd_state::cam(ctx),
        Cmd::Click { x, y, right } => cmd_click::click(x, y, right),
        Cmd::Region => cmd_region::region(ctx),
        Cmd::Save => {
            crate::app::save_load::save_now(ctx.session, &*ctx.world, &*ctx.actors, ctx.play);
            "OK saved to the active slot".to_string()
        }
        Cmd::Quit => {
            ctx.session.quit = true;
            "OK quit".to_string()
        }
        Cmd::Press { key, frames } => cmd_move::press(&key, frames),
        Cmd::Move { dir, seconds } => cmd_move::walk(&dir, seconds),
        Cmd::Shot(opts) => super::cmd_shot::shot(ctx, opts),
        Cmd::Tp(target) => cmd_world::tp(ctx, target),
        Cmd::Time(hour) => cmd_world::time(ctx, hour),
        Cmd::Give { item, count } => cmd_world::give(ctx, &item, count),
        Cmd::SpawnZombie(n) => cmd_world::spawn_zombies(ctx, n),
        Cmd::Drop { item, count } => cmd_world::drop_item(ctx, &item, count),
        Cmd::Build(part) => cmd_world::build(ctx, &part),
        Cmd::Equip(item) => cmd_world::equip(ctx, &item),
        Cmd::Ride(kind) => cmd_mount::ride(ctx, &kind),
        Cmd::Dismount => cmd_mount::dismount(ctx),
        Cmd::Near { radius, kind } => cmd_near::near(ctx, radius, kind.as_deref()),
        Cmd::Goto(id) => cmd_goto::goto(ctx, &id),
        Cmd::Face(id) => cmd_face::face(ctx, &id),
        Cmd::Act(frames) => cmd_act::act(ctx, frames),
        Cmd::Pose => cmd_pose::pose(ctx),
        Cmd::Ui => cmd_ui::ui(ctx),
        Cmd::Checks => cmd_check::checks(ctx),
    }
}
