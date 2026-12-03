//! Tests of sight on a dark floor (ticket 1278): what each side sees, the
//! attacks refused at units it can't see, the hints, and the AI and the
//! bots acting only on what their side sees.

use super::bots::random_play;
use super::*;
use crate::ai::{AiWeights, next_command};

/// A battle of `units` on the open test map, dark.
fn dark(units: Vec<Unit>) -> BattleState {
    let mut setup = setup(units);
    setup.map.dark = true;
    start(setup)
}

/// With a bow reaching 1 to 3 tiles.
fn archer(u: Unit) -> Unit {
    carrying(u, &[weapon(1, 3, 3)])
}

#[test]
fn a_unit_sees_a_circle_of_radius_2_five_wide_without_its_corners() {
    let o = p(0, 0);
    let seen: Vec<Pos> = (-3..=3)
        .flat_map(|y| (-3..=3).map(move |x| p(x, y)))
        .filter(|&t| in_sight(o, t))
        .collect();
    assert_eq!(seen.len(), 21);
    assert!(in_sight(o, p(2, 1)) && in_sight(o, p(-1, -2)) && in_sight(o, o));
    assert!(!in_sight(o, p(2, 2)) && !in_sight(o, p(3, 0)) && !in_sight(o, p(0, -3)));
}

#[test]
fn on_a_lit_map_every_side_sees_everything_and_has_no_hints() {
    let s = start(setup(cast()));
    assert!(!s.is_dark());
    assert_eq!(s.visible_to(Faction::Player).len(), 8 * 5);
    assert!(s.sees(Faction::Player, p(7, 2)));
    assert_eq!(s.seen_units(Faction::Player).len(), 4);
    assert_eq!(s.hints(Faction::Player), []);
}

#[test]
fn on_a_dark_map_a_side_sees_round_its_own_units_and_its_allies() {
    let mut units = cast();
    units.push(unit(5, Faction::Ally, p(5, 4)));
    let s = dark(units);
    let seen = s.visible_to(Faction::Player);
    for t in seen.iter() {
        let near = [p(0, 0), p(0, 2), p(5, 4)].iter().any(|&u| in_sight(u, t));
        assert!(near, "{t:?}");
    }
    assert!(seen.contains(p(2, 1)) && seen.contains(p(5, 2)) && !seen.contains(p(7, 0)));
    let ids = |f| -> Vec<u32> { s.seen_units(f).iter().map(|u| u.id.0).collect() };
    assert_eq!(ids(Faction::Player), [1, 2, 5]);
    assert_eq!(ids(Faction::Enemy), [3, 4]);
}

#[test]
fn an_attack_at_a_unit_the_side_cant_see_is_refused() {
    let units = vec![
        archer(lord(1, p(0, 0))),
        unit(2, Faction::Player, p(0, 4)),
        unit(3, Faction::Enemy, p(3, 0)),
    ];
    let mut s = dark(units.clone());
    // Three tiles away: out of sight.
    refused_act(
        &mut s,
        1,
        p(0, 0),
        attack(3),
        CommandError::Unseen(UnitId(3)),
    );
    // From a tile one nearer, it is in sight.
    act(&mut s, 1, p(1, 0), attack(3));
    // In the light the same shot is fine.
    let mut lit = start(setup(units));
    act(&mut lit, 1, p(0, 0), attack(3));
}

#[test]
fn a_unit_of_the_side_near_the_target_lets_another_shoot_it() {
    let units = vec![
        archer(lord(1, p(0, 0))),
        unit(2, Faction::Player, p(4, 1)),
        unit(3, Faction::Enemy, p(3, 0)),
    ];
    let mut s = dark(units);
    act(&mut s, 1, p(0, 0), attack(3));
}

#[test]
fn hints_give_a_direction_a_fuzzy_count_and_a_nearness() {
    // Players at (0,0) and (0,2): the centre is (0,1); the enemies at
    // (7,0) and (7,2) lie east of it, 7 tiles from the nearest player.
    let s = dark(cast());
    assert_eq!(
        s.hints(Faction::Player),
        [Hint {
            dir: Compass::E,
            amount: Amount::Few,
            nearness: Nearness::Far,
        }]
    );
    // An enemy in sight is no hint; one past the reach neither.
    let mut units = cast();
    units[2].pos = p(2, 1);
    let s = dark(units);
    assert_eq!(s.hints(Faction::Player)[0].amount, Amount::One);
}

#[test]
fn directions_amounts_and_nearness_are_bucketed() {
    assert_eq!(Compass::of(5, 1), Compass::E);
    assert_eq!(Compass::of(-1, -5), Compass::N);
    assert_eq!(Compass::of(3, 3), Compass::SE);
    assert_eq!(Compass::of(-2, 3), Compass::SW);
    assert_eq!(Compass::of(0, 0), Compass::N);
    for dir in Compass::ALL {
        let (dx, dy) = dir.step();
        assert_eq!(Compass::of(dx * 4, dy * 4), dir);
    }
    let amounts = [1, 2, 3, 4, 9].map(Amount::of);
    assert_eq!(
        amounts,
        [
            Amount::One,
            Amount::Few,
            Amount::Few,
            Amount::Many,
            Amount::Many
        ]
    );
    let near = [3, 4, 5, 6, 7, 10].map(Nearness::of);
    assert_eq!(
        near,
        [
            Nearness::Close,
            Nearness::Close,
            Nearness::Near,
            Nearness::Near,
            Nearness::Far,
            Nearness::Far
        ]
    );
}

#[test]
fn an_enemy_that_sees_nobody_waits_where_it_is() {
    let units = vec![lord(1, p(0, 0)), unit(3, Faction::Enemy, p(7, 2))];
    let wait = Command::Act {
        unit: UnitId(3),
        dest: p(7, 2),
        action: UnitAction::Wait,
    };
    let mut s = dark(units.clone());
    end(&mut s);
    assert_eq!(next_command(&s, &AiWeights::STARTING), Some(wait.clone()));
    // In the light it comes at the lord.
    let mut lit = start(setup(units));
    end(&mut lit);
    assert_ne!(next_command(&lit, &AiWeights::STARTING), Some(wait));
}

#[test]
fn the_players_side_walks_towards_its_hint_when_it_sees_nobody() {
    let units = vec![lord(1, p(0, 2)), unit(3, Faction::Enemy, p(7, 2))];
    let s = dark(units);
    let Some(Command::Act { dest, .. }) = next_command(&s, &AiWeights::STARTING) else {
        panic!("no command");
    };
    assert!(dest.x > 0, "{dest:?}");
}

#[test]
fn a_dark_map_is_saved_and_a_lit_one_doesnt_say_so() {
    let s = dark(cast());
    let saved = ron::to_string(&s).unwrap();
    assert!(saved.contains("dark:true"), "{saved}");
    let mut loaded: BattleState = ron::from_str(&saved).unwrap();
    loaded.tables = s.tables.clone();
    assert!(loaded.is_dark());
    assert_eq!(loaded, s);
    let lit = ron::to_string(&start(setup(cast()))).unwrap();
    assert!(!lit.contains("dark"));
}

proptest! {
    #![proptest_config(ProptestConfig {
        max_shrink_iters: 32,
        max_shrink_time: 5_000,
        ..ProptestConfig::with_cases(64)
    })]

    /// Over random play on dark maps, nobody's legal command or the AI's
    /// (the bots') ever attacks a unit its side wouldn't see.
    #[test]
    fn no_side_acts_on_a_unit_it_cant_see(
        setup in arb_setup(),
        choices in prop::collection::vec(any::<u16>(), 120),
    ) {
        let mut setup = setup;
        setup.map.dark = true;
        random_play(setup, &choices, |s, legal| {
            let ai = next_command(s, &AiWeights::STARTING);
            if let Some(cmd) = &ai {
                prop_assert!(legal.contains(cmd), "{:?} not in {:?}", cmd, legal);
            }
            for cmd in legal.iter().chain(&ai) {
                let Command::Act { unit, dest, action } = cmd else {
                    continue;
                };
                let target = match action {
                    UnitAction::Attack { target, .. }
                    | UnitAction::Cast { target: CastTarget::Unit(target), .. } => *target,
                    _ => continue,
                };
                let (Some(actor), Some(target)) = (s.unit(*unit), s.unit(target)) else {
                    continue;
                };
                if actor.faction.is_hostile_to(target.faction) {
                    prop_assert!(
                        s.sees_from(actor, *dest, target.pos),
                        "{:?} at an unseen unit",
                        cmd
                    );
                }
            }
            Ok(())
        })?;
    }
}
