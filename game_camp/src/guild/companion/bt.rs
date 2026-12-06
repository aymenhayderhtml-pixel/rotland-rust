//! Behavior tree execution for smart companions using `bonsai-bt` 0.14 (S7).

use bonsai_bt::{Behavior, Event, Status, UpdateArgs, BT};

use super::utility::CompanionIntent;

/// Leaf actions evaluated by the companion `bonsai-bt` behavior tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompanionBtAction {
    IsNotDowned,
    IsIntent(CompanionIntent),
    ExecuteRetreat,
    ExecuteProtect,
    ExecuteHeal,
    ExecuteReload,
    ExecuteCover,
    ExecuteCombatOrOrder,
}

/// Blackboard shared across nodes during a single companion BT tick.
#[derive(Clone, Debug)]
pub struct CompanionBtBlackboard {
    pub downed: bool,
    pub intent: CompanionIntent,
    pub chosen_action: CompanionIntent,
    pub reload_done: bool,
    pub heal_done: bool,
    pub in_cover: bool,
}

impl Default for CompanionBtBlackboard {
    fn default() -> Self {
        Self {
            downed: false,
            intent: CompanionIntent::CombatOrOrder,
            chosen_action: CompanionIntent::CombatOrOrder,
            reload_done: false,
            heal_done: false,
            in_cover: false,
        }
    }
}

/// Builds the reactive `bonsai-bt` behavior tree for a companion.
///
/// Priority branches match utility-scored intentions:
/// 1. Guard: `IsNotDowned`
/// 2. Reactive `Select`: Retreat -> Protect -> Heal -> Reload -> TakeCover -> CombatOrOrder.
pub fn build_companion_bt() -> BT<CompanionBtAction, CompanionBtBlackboard> {
    use Behavior::{Action, Select, Sequence};

    let branch = |intent: CompanionIntent, exec: CompanionBtAction| {
        Sequence(vec![
            Action(CompanionBtAction::IsIntent(intent)),
            Action(exec),
        ])
        .memory(false)
    };

    let tree = Sequence(vec![
        Action(CompanionBtAction::IsNotDowned),
        Select(vec![
            branch(CompanionIntent::Retreat, CompanionBtAction::ExecuteRetreat),
            branch(CompanionIntent::Protect, CompanionBtAction::ExecuteProtect),
            branch(CompanionIntent::Heal, CompanionBtAction::ExecuteHeal),
            branch(CompanionIntent::Reload, CompanionBtAction::ExecuteReload),
            branch(CompanionIntent::TakeCover, CompanionBtAction::ExecuteCover),
            Action(CompanionBtAction::ExecuteCombatOrOrder),
        ])
        .memory(false),
    ])
    .memory(false);

    BT::new(tree, CompanionBtBlackboard::default())
}

/// Advances the companion's `bonsai-bt` tree by `dt` seconds and returns the chosen tactical action.
pub fn step_companion_bt(
    bt: &mut BT<CompanionBtAction, CompanionBtBlackboard>,
    downed: bool,
    intent: CompanionIntent,
    in_cover: bool,
    dt: f32,
) -> CompanionIntent {
    {
        let bb = bt.blackboard_mut();
        bb.downed = downed;
        bb.intent = intent;
        bb.in_cover = in_cover;
        bb.chosen_action = CompanionIntent::CombatOrOrder;
    }

    if bt.is_finished() {
        bt.reset_bt();
    }

    let event = Event::from(UpdateArgs { dt });
    let _ = bt.tick(&event, &mut |args, bb| match args.action {
        CompanionBtAction::IsNotDowned => {
            if bb.downed {
                (Status::Failure, args.dt)
            } else {
                (Status::Success, args.dt)
            }
        }
        CompanionBtAction::IsIntent(expected) => {
            if bb.intent == *expected {
                (Status::Success, args.dt)
            } else {
                (Status::Failure, args.dt)
            }
        }
        CompanionBtAction::ExecuteRetreat => {
            bb.chosen_action = CompanionIntent::Retreat;
            (Status::Running, 0.0)
        }
        CompanionBtAction::ExecuteProtect => {
            bb.chosen_action = CompanionIntent::Protect;
            (Status::Running, 0.0)
        }
        CompanionBtAction::ExecuteHeal => {
            bb.chosen_action = CompanionIntent::Heal;
            if bb.heal_done {
                bb.heal_done = false;
                (Status::Success, args.dt)
            } else {
                (Status::Running, 0.0)
            }
        }
        CompanionBtAction::ExecuteReload => {
            bb.chosen_action = CompanionIntent::Reload;
            if bb.reload_done {
                bb.reload_done = false;
                (Status::Success, args.dt)
            } else {
                (Status::Running, 0.0)
            }
        }
        CompanionBtAction::ExecuteCover => {
            bb.chosen_action = CompanionIntent::TakeCover;
            if bb.in_cover {
                (Status::Success, args.dt)
            } else {
                (Status::Running, 0.0)
            }
        }
        CompanionBtAction::ExecuteCombatOrOrder => {
            bb.chosen_action = CompanionIntent::CombatOrOrder;
            (Status::Success, args.dt)
        }
    });

    if bt.is_finished() {
        bt.reset_bt();
    }

    bt.blackboard().chosen_action
}
