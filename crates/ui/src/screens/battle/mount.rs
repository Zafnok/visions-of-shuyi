//! Getting a rider off and back on her horse from the battle screen
//! (ticket 1455; the rules are 0334's, `docs/design/terrain.md`, *Getting
//! off and back on a horse*). The action menu's `Dismount` (`Mount` on
//! foot) line and the optional Toggle mount key do the same thing, and only
//! when the core offers it ([`BattleState::actions_at`]):
//!
//! - **before moving** (the menu on the unit's own tile, or the key while it
//!   is selected): [`Command::SetMount`] at once, then the unit is selected
//!   again with its new move range ([`Effect::Reselect`]);
//! - **after moving**: the change is remembered on the selection
//!   ([`Selection::mount`]) and sent with the unit's `Act` (every builder
//!   reads [`Selection::mount_flag`]); the menu's lists and forecasts read
//!   the battle with it ([`Selection::acting`], [`Selection::attacks`]).
//!   It is offered once: not again once remembered. Cancelling the menu
//!   drops it.

use alloc::rc::Rc;

use trpg_core::{ActionKind, BattleState, Command, PlannedMove, Pos};

use super::attack::AttackFrom;
use super::mode::{Effect, Mode, Selection, open_menu};

/// A rider's change of mount after moving, remembered on the selection
/// until the unit acts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountChange {
    /// Off the horse (`true`) or back on.
    pub on_foot: bool,
    /// The move, planned as the unit stands before the change: the `Act`
    /// checks its move so, and its action after the change.
    planned: PlannedMove,
    /// The battle with the unit changed ([`BattleState::with_mount`]).
    acting: Rc<BattleState>,
}

impl Selection {
    /// The `Act`'s `mount`: `Some(on_foot)` once a change after moving is
    /// remembered, else `None`.
    pub fn mount_flag(&self) -> Option<bool> {
        self.mount.as_ref().map(|m| m.on_foot)
    }

    /// The battle the unit acts in: `state`, or its copy with the
    /// remembered change. Forecasts and the side panel read this one.
    pub fn acting<'a>(&'a self, state: &'a BattleState) -> &'a BattleState {
        self.mount.as_ref().map_or(state, |m| &m.acting)
    }

    /// The unit's attacks from its path's end, in the battle it acts in.
    pub fn attacks<'a>(&'a self, state: &'a BattleState) -> AttackFrom<'a> {
        match &self.mount {
            Some(m) => AttackFrom::planned(&m.acting, self.unit, self.dest(), m.planned.clone()),
            None => AttackFrom::new(state, self.unit, self.dest()),
        }
    }

    /// Remembers getting off (`on_foot`) or back on at the path's end, a
    /// change after moving. Nothing if the core plans no move there.
    pub fn remember_mount(&mut self, state: &BattleState, on_foot: bool) {
        if let Ok(planned) = state.plan_move(self.unit, self.dest()) {
            let acting = Rc::new(state.with_mount(self.unit, on_foot));
            self.mount = Some(MountChange {
                on_foot,
                planned,
                acting,
            });
        }
    }

    /// Whether the path ends on the unit's own tile: a change there is one
    /// before moving.
    fn unmoved(&self) -> bool {
        self.dest() == self.origin()
    }
}

/// The change the core offers `sel`'s unit at its path's end: `Some(true)`
/// to get off, `Some(false)` to get back on. None once a change is
/// remembered (it is once a turn).
pub fn offered(state: &BattleState, sel: &Selection) -> Option<bool> {
    if sel.mount.is_some() {
        return None;
    }
    offered_at(state, sel, sel.dest())
}

/// The change the core offers `sel`'s unit at `dest`.
fn offered_at(state: &BattleState, sel: &Selection, dest: Pos) -> Option<bool> {
    state
        .actions_at(sel.unit, dest)
        .into_iter()
        .find_map(|kind| match kind {
            ActionKind::Dismount => Some(true),
            ActionKind::Mount => Some(false),
            _ => None,
        })
}

/// Gets `sel`'s unit off (`on_foot`) or back on: before moving, the
/// command, then the unit selected again; after moving, the change
/// remembered and the action menu again.
pub fn change(mut sel: Selection, on_foot: bool, state: &BattleState) -> (Mode, Effect) {
    if sel.unmoved() {
        let cmd = Command::SetMount {
            unit: sel.unit,
            on_foot,
        };
        return (Mode::default(), Effect::Reselect(cmd, sel.unit));
    }
    sel.remember_mount(state, on_foot);
    (open_menu(sel, state), Effect::None)
}

/// What the Toggle mount key does in `mode`, if the core offers it: the
/// change, before moving while the unit is selected (whatever its path),
/// at the path's end in its action menu. None in other modes.
pub fn toggled(mode: &Mode, state: &BattleState) -> Option<bool> {
    match mode {
        Mode::Selected(sel) => offered_at(state, sel, sel.origin()),
        Mode::ActionMenu { sel, .. } => offered(state, sel),
        _ => None,
    }
}

/// The Toggle mount key in `mode`: what the menu line does there
/// ([`toggled`]); else the mode as it is.
pub fn toggle(mode: Mode, state: &BattleState) -> (Mode, Effect) {
    let Some(on_foot) = toggled(&mode, state) else {
        return (mode, Effect::None);
    };
    match mode {
        Mode::Selected(mut sel) => {
            sel.path.truncate(1);
            change(sel, on_foot, state)
        }
        Mode::ActionMenu { sel, .. } => change(sel, on_foot, state),
        other => (other, Effect::None),
    }
}
