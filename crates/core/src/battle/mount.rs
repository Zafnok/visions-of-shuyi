//! Getting off and back on a horse (`docs/design/terrain.md`, ticket 0083;
//! built by 0334): when a rider may change, [`super::Command::SetMount`] before
//! moving and an `Act`'s `mount` after moving. What being on foot changes
//! is [`crate::mount`]'s.

use crate::prelude::*;

use super::{BattleState, CommandError, Event};
use crate::geom::Pos;
use crate::mount::Mount;
use crate::unit::{Faction, Unit, UnitId};

impl BattleState {
    /// Whether ready `unit`, standing at `dest` (its own tile before moving,
    /// where its move ends after), may get off (`on_foot`) or back on
    /// there:
    /// - a player unit ([`CommandError::PlayerOnly`]: enemies never do, and
    ///   neither does any other side the AI plays, *the agent's starting
    ///   rule*);
    /// - of a class that can ([`CommandError::NotARider`]);
    /// - that hasn't changed this phase or acted
    ///   ([`CommandError::MountLocked`]);
    /// - not already so ([`CommandError::NoMountChange`]);
    /// - getting on only where a horse can go: not in a river
    ///   ([`CommandError::NoHorseHere`], *the agent's starting rule*).
    pub(super) fn check_mount(
        &self,
        unit: &Unit,
        on_foot: bool,
        dest: Pos,
    ) -> Result<(), CommandError> {
        if unit.faction != Faction::Player {
            return Err(CommandError::PlayerOnly(unit.id));
        }
        let class = self.class_of(unit)?;
        if !Unit::can_dismount(class) {
            return Err(CommandError::NotARider(unit.id));
        }
        if unit.mount.locked {
            return Err(CommandError::MountLocked(unit.id));
        }
        if unit.mount.on_foot == on_foot {
            return Err(CommandError::NoMountChange(unit.id));
        }
        if !on_foot && !self.enterable(dest, class.movement_type) {
            return Err(CommandError::NoHorseHere(dest));
        }
        Ok(())
    }

    /// Validates a [`Command::SetMount`]: a ready unit, before it moves.
    pub(super) fn plan_set_mount(&self, id: UnitId, on_foot: bool) -> Result<(), CommandError> {
        let unit = self.check_ready(id)?;
        self.check_mount(unit, on_foot, unit.pos)
    }

    /// Whether unit `id` may get off (`on_foot`) or back on at `dest`: before
    /// moving ([`Command::SetMount`]) if `dest` is its own tile, else as part
    /// of an `Act` there. For the action menu ([`Self::actions_at`]).
    pub(super) fn can_change_mount(&self, id: UnitId, dest: Pos, on_foot: bool) -> bool {
        self.check_ready(id)
            .is_ok_and(|u| self.check_mount(u, on_foot, dest).is_ok())
    }

    /// A copy of the battle with unit `id` on foot (`on_foot`) or mounted,
    /// changing nothing else: what an `Act` with that `mount` checks its
    /// action against, and what the screen previews an action after an
    /// after-move change with. The copy as it is if there is no such unit.
    #[must_use]
    pub fn with_mount(&self, id: UnitId, on_foot: bool) -> BattleState {
        let mut copy = self.clone();
        if let Some(unit) = copy.unit_mut(id) {
            unit.mount.on_foot = on_foot;
        }
        copy
    }

    /// An `Act`'s move of unit `id` along `path`, then its change of `mount`
    /// (if any) at the end: whether it still stands to act. A rider's mount
    /// is locked until its next phase either way: it is acting. (A unit
    /// with no horse is left as it is, so its state, its saves and the
    /// recorded hashes don't change.)
    pub(super) fn walk_to_act(
        &mut self,
        id: UnitId,
        path: Vec<Pos>,
        mount: Option<bool>,
        events: &mut Vec<Event>,
    ) -> bool {
        let rider = self
            .unit(id)
            .and_then(|u| self.class_of(u).ok())
            .is_some_and(Unit::can_dismount);
        if let Some(unit) = self.unit_mut(id).filter(|_| rider) {
            unit.mount.locked = true;
        }
        if !self.walk(id, path, events) {
            return false;
        }
        if let Some(on_foot) = mount {
            self.set_mount(id, on_foot, events);
        }
        true
    }

    /// Gets unit `id` off (`on_foot`) or back on (already validated): it
    /// can't change again until its next phase.
    pub(super) fn set_mount(&mut self, id: UnitId, on_foot: bool, events: &mut Vec<Event>) {
        if let Some(unit) = self.unit_mut(id) {
            unit.mount = Mount {
                on_foot,
                locked: true,
            };
            events.push(Event::MountChanged { unit: id, on_foot });
        }
    }
}
