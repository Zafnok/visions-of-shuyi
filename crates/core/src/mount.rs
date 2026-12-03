//! A rider on foot (`docs/design/terrain.md`, *Getting off and back on a
//! horse*, ticket 0083; built by 0334): the one place that says what being
//! off the horse changes. Movement, combat, the AI's flow field, the danger
//! zone and the bots ask a unit here, never its class directly:
//!
//! - its movement type: [`Unit::movement_type`], the class's
//!   [`on_foot`](ClassDef::on_foot) one (`foot`, or `armored` for an
//!   `Armored` class) instead of `mounted`;
//! - its tags: [`Unit::tags`], without `Mounted` (so spears and Unhorse lose
//!   their effectiveness), `Armored` kept;
//! - its Mov and Spd: [`Unit::mount_stats`], Mov [`ON_FOOT_MOV`] and Spd
//!   [`ON_FOOT_SPD`]. Its weapons, skills and other stats don't change.
//!
//! When a unit may get off or back on, and the command that does it, are
//! the battle's ([`crate::battle`], *Getting off and back on a horse*).

use serde::{Deserialize, Serialize};

use crate::class::{ClassDef, UnitTags};
use crate::stats::{StatValue, Stats};
use crate::terrain::MovementTypeId;
use crate::unit::Unit;

/// Mov of a rider on foot, added to its own: Tamsin 7 → 5, a foot
/// soldier's (`terrain.md`; *tunable*, and *the agent's starting value*
/// for the classes other than Rider). Never below 0.
pub const ON_FOOT_MOV: StatValue = -2;

/// Spd of a rider on foot, added to its own, like Three Houses' cavalry
/// (`terrain.md`; *tunable*).
pub const ON_FOOT_SPD: StatValue = 2;

/// A rider's horse, on [`Unit::mount`]. Mounted and free to change by
/// default, as every unit starts a battle.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Mount {
    /// Off its horse: it moves, fights and shows its stats as a rider on
    /// foot. Only a unit of a class with an [on-foot](ClassDef::on_foot)
    /// movement type is ever on foot.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub on_foot: bool,
    /// It can't get off or back on again until its next phase: it already
    /// did this phase, or it has acted (an `Act`; Unbroken Stride makes a
    /// unit ready again after acting, and it still can't).
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub locked: bool,
}

impl Mount {
    /// Whether it is mounted and free to change: what a save leaves out.
    pub fn is_default(&self) -> bool {
        *self == Mount::default()
    }
}

impl Unit {
    /// How terrain costs are looked up for the unit, of class `class`: the
    /// class's on-foot movement type while it is [on foot](Mount::on_foot).
    pub fn movement_type(&self, class: &ClassDef) -> MovementTypeId {
        class
            .on_foot
            .filter(|_| self.mount.on_foot)
            .unwrap_or(class.movement_type)
    }

    /// The unit's tags for weapon effectiveness, of class `class`: no
    /// `Mounted` while it is on foot.
    pub fn tags(&self, class: &ClassDef) -> UnitTags {
        UnitTags {
            mounted: class.tags.mounted && !self.mount.on_foot,
            ..class.tags
        }
    }

    /// The unit's own stats as it stands: on foot, Mov [`ON_FOOT_MOV`] (never
    /// below 0) and Spd [`ON_FOOT_SPD`]. Gear, skills and timed effects
    /// count on top of these.
    pub fn mount_stats(&self) -> Stats {
        let mut stats = self.stats;
        if self.mount.on_foot {
            stats.mov = stats.mov.saturating_add(ON_FOOT_MOV).max(0);
            stats.spd = stats.spd.saturating_add(ON_FOOT_SPD);
        }
        stats
    }

    /// Whether the unit, of class `class`, can ever get off its horse: its
    /// class has an on-foot movement type.
    pub fn can_dismount(class: &ClassDef) -> bool {
        class.on_foot.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::class::{ClassId, ClassTable, UnitTag, UnitTags};
    use crate::geom::Pos;
    use crate::testing;
    use crate::unit::{Faction, UnitId};

    fn rider() -> ClassDef {
        ClassDef {
            movement_type: MovementTypeId(1),
            on_foot: Some(MovementTypeId(0)),
            tags: UnitTags::from_tags(&[UnitTag::Mounted]),
            ..testing::class("rider")
        }
    }

    fn tamsin(on_foot: bool) -> Unit {
        let class = rider();
        let table = ClassTable {
            classes: [(class.id.clone(), class)].into(),
            ..ClassTable::default()
        };
        let rider = ClassId("rider".into());
        let pos = Pos { x: 0, y: 0 };
        let mut unit = Unit::generic(UnitId(1), &rider, &table, 1, Faction::Player, pos)
            .unwrap_or_else(|e| panic!("{e:?}"));
        unit.stats.mov = 7;
        unit.stats.spd = 5;
        unit.mount.on_foot = on_foot;
        unit
    }

    #[test]
    fn on_foot_she_moves_as_foot_without_mounted_with_mov_5_and_spd_7() {
        let class = rider();
        let riding = tamsin(false);
        assert_eq!(riding.movement_type(&class), MovementTypeId(1));
        assert!(riding.tags(&class).mounted);
        assert_eq!((riding.mount_stats().mov, riding.mount_stats().spd), (7, 5));
        let walking = tamsin(true);
        assert_eq!(walking.movement_type(&class), MovementTypeId(0));
        assert_eq!(walking.tags(&class), UnitTags::default());
        assert_eq!(
            (walking.mount_stats().mov, walking.mount_stats().spd),
            (5, 7)
        );
        assert_eq!(walking.mount_stats().str, riding.mount_stats().str);
    }

    #[test]
    fn an_armored_rider_on_foot_keeps_armored() {
        let class = ClassDef {
            on_foot: Some(MovementTypeId(2)),
            tags: UnitTags::from_tags(&[UnitTag::Mounted, UnitTag::Armored]),
            ..rider()
        };
        let walking = tamsin(true);
        assert_eq!(walking.movement_type(&class), MovementTypeId(2));
        assert_eq!(
            walking.tags(&class),
            UnitTags::from_tags(&[UnitTag::Armored])
        );
    }

    #[test]
    fn mov_on_foot_never_goes_below_zero() {
        let mut unit = tamsin(true);
        unit.stats.mov = 1;
        assert_eq!(unit.mount_stats().mov, 0);
    }

    #[test]
    fn only_a_class_with_an_on_foot_movement_type_can_get_off() {
        assert!(Unit::can_dismount(&rider()));
        assert!(!Unit::can_dismount(&testing::class("fighter")));
    }
}
