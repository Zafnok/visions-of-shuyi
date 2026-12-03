//! The persona bots (ticket 0506, `docs/design/playtest-bots.md`): Casual,
//! Normal and Hardcore, each the engine's turn planner ([`TurnPlan`],
//! engine#2128) with settings and a scoring of its own, read from
//! `crates/bots/personas.ron`.
//!
//! Skill is the thinking budget and the mistakes ([`PlanSettings`]: how
//! many commands it weighs at each step, how many partial turns it keeps,
//! how many of its own commands a plan holds, on how many copies, how far
//! its pick may stray from the best); the player type is what it scores
//! ([`Weights`]). The search is the engine's: it plans only the persona's
//! own turn and never plays the enemy's out (Nick, 2026-10-21: a bot
//! knows the danger zone and the forecasts, not the enemy's mind). The
//! game's parts are here: which commands are tried first ([`order`]), the
//! scoring ([`Tally`], with the danger the units stand in) and the talk
//! rule ([`PersonaBot`]).

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::rc::Rc;

use serde::Deserialize;
use shuyi_core::bots::playtest::bot_seed;
use shuyi_core::prelude::{Bot, Grid};
use shuyi_core::{Evaluate, Order, PlanSettings, TurnPlan};
use trpg_core::{
    AiBehavior, AiWeights, BattleState, CastTarget, Command, Faction, GameMode, ItemId, Objective,
    Outcome, Phase, Pos, SideForecast, SpellId, Unit, UnitAction, UnitId, legal_commands,
    next_command, threat_area,
};

use memo::Memo;

mod memo;

/// Points for each thing a playout changed, added up into its score
/// (higher is better): a cost is a negative weight. What is counted is
/// [`Tally`]'s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weights {
    /// The battle won.
    pub won: i32,
    /// The battle lost.
    pub lost: i32,
    /// Each lord that fell.
    pub lord_fell: i32,
    /// Each other player unit that fell (died, or retreated in Casual).
    pub unit_fell: i32,
    /// Each HP the standing player units other than lords lost (a heal
    /// counts back).
    pub hp_lost: i32,
    /// Each HP the standing lords lost.
    pub lord_hp_lost: i32,
    /// Each enemy that fell.
    pub enemy_fell: i32,
    /// Each step towards the objective ([`Tally::progress`]).
    pub progress: i32,
    /// Each tile the player's units came closer to their goal
    /// ([`Tally::approach`]).
    pub approach: i32,
    /// Each HP of a non-lord player unit the enemies threatening it are
    /// expected to take, by their forecasts ([`Tally::exposed`]).
    pub exposed: i32,
    /// The same for the lords.
    pub lord_exposed: i32,
    /// Each non-lord player unit that falls if every enemy threatening it
    /// strikes and hits ([`Tally::at_risk`]).
    pub at_risk: i32,
    /// The same for the lords.
    pub lord_at_risk: i32,
    /// Each enemy HP the player units are expected to take back when the
    /// enemies that can reach them strike ([`Tally::counter`]).
    pub counter: i32,
    /// Each turn that began.
    pub turns: i32,
    /// Each battle-pack item used.
    pub items: i32,
    /// Each house saved, less each house burned ([`Tally::houses`]).
    pub houses: i32,
}

/// One player type: the mode it plays and how it thinks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Persona {
    /// The game mode it plays in.
    pub mode: GameMode,
    /// Its thinking budget and mistakes.
    pub settings: PlanSettings,
    /// What it cares about.
    pub weights: Weights,
}

/// The personas by name, as `personas.ron` lists them.
pub type Personas = BTreeMap<String, Persona>;

/// Reads `personas.ron`.
pub fn personas_from_ron(text: &str) -> Result<Personas, String> {
    ron::from_str(text).map_err(|e| format!("personas: {e}"))
}

/// What changed for the player between the state a decision began in and
/// the end of a playout. A [`Persona`] weighs each count ([`Tally::score`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tally {
    /// 1 if the battle was won.
    pub won: i64,
    /// 1 if the battle was lost.
    pub lost: i64,
    /// Lords that fell.
    pub lord_fell: i64,
    /// Other player units that fell.
    pub unit_fell: i64,
    /// HP the standing non-lord player units lost (less what they healed).
    pub hp_lost: i64,
    /// HP the standing lords lost (less what they healed).
    pub lord_hp_lost: i64,
    /// Enemies that fell, or went down (a boss who can't be killed).
    pub enemy_fell: i64,
    /// Progress towards the objective: in a rout, the enemies' HP taken; in
    /// a boss fight, the boss's; in a seize, how many tiles closer the
    /// nearest unit that may seize got, walking; in an escape (0319), how many units
    /// got out; nothing in a survive.
    pub progress: i64,
    /// Tiles the standing player units came closer to their goal, all
    /// added up: the nearest enemy in a rout, the boss, the tile to seize,
    /// the exit area (a unit that escaped reached it); nothing in a
    /// survive. Without it a search that looks one reply
    /// ahead has no reason to walk towards enemies that hold their ground.
    pub approach: i64,
    /// Where the playout ends, the HP the non-lord player units stand to
    /// lose in the enemies' next phase: for each, the expected damage of
    /// every enemy that can reach it (the danger zone; one that never moves
    /// only from its own tile), by the forecast a player reads off, at most
    /// its HP. Whom the enemies will choose isn't known, so every threat
    /// counts. It is the same at the start for every candidate, so it is
    /// counted at the end only.
    pub exposed: i64,
    /// The same for the lords, unless a lord is the last player unit
    /// standing where only the enemies' fall wins (a rout, a boss): then
    /// waiting can't win, and its danger isn't counted.
    pub lord_exposed: i64,
    /// Where the playout ends, the non-lord player units that would fall if
    /// every enemy that can reach them struck and hit.
    pub at_risk: i64,
    /// The same for the lords.
    pub lord_at_risk: i64,
    /// Where the playout ends, the HP the player units are expected to take
    /// back from the enemies that can reach them, by the same forecasts
    /// (the counter side), at most each enemy's HP: a sturdy unit in a
    /// guard's reach is bait as well as a target.
    pub counter: i64,
    /// Turns that began.
    pub turns: i64,
    /// Battle-pack items used.
    pub items: i64,
    /// Houses saved less houses burned, in a battle with a village goal
    /// (0313).
    pub houses: i64,
}

impl Tally {
    /// What changed from `start` to `end`, a later state of the same battle.
    pub fn between(start: &BattleState, end: &BattleState) -> Tally {
        Tally::with_memo(start, end, &Memo::default())
    }

    /// [`Tally::between`], with the flow fields and threat areas `memo`
    /// keeps (0537).
    fn with_memo(start: &BattleState, end: &BattleState, memo: &Memo) -> Tally {
        let danger = danger(end, memo);
        let fell = end.fallen().get(start.fallen().len()..).unwrap_or_default();
        let fell_count = |keep: &dyn Fn(&Unit) -> bool| count(fell.iter().filter(|u| keep(u)));
        let went_down = end.down().get(start.down().len()..).unwrap_or_default();
        // A beast's fall counts too: it is hostile to the player (1095).
        let enemy = |u: &&Unit| u.faction.is_hostile_to(Faction::Player);
        let hp_lost = |lord: bool| -> i64 {
            start
                .units()
                .iter()
                .filter(|u| u.faction == Faction::Player && u.is_lord == lord)
                .filter_map(|u| Some(i64::from(u.hp - end.unit(u.id)?.hp)))
                .sum()
        };
        Tally {
            won: i64::from(end.outcome() == Some(Outcome::Victory)),
            lost: i64::from(end.outcome() == Some(Outcome::Defeat)),
            lord_fell: fell_count(&|u| u.faction == Faction::Player && u.is_lord),
            unit_fell: fell_count(&|u| u.faction == Faction::Player && !u.is_lord),
            hp_lost: hp_lost(false),
            lord_hp_lost: hp_lost(true),
            enemy_fell: count(fell.iter().chain(went_down).filter(enemy)),
            progress: progress(start, end, memo),
            approach: approach(start, end, memo),
            exposed: danger.exposed,
            lord_exposed: danger.lord_exposed,
            at_risk: danger.at_risk,
            lord_at_risk: danger.lord_at_risk,
            counter: danger.counter,
            turns: i64::from(end.turn()) - i64::from(start.turn()),
            items: count(start.pack().items.iter()) - count(end.pack().items.iter()),
            houses: houses(end) - houses(start),
        }
    }

    // engine-friction: engine#2130, moves (game 1180 deletes it)
    /// The counts weighed by `weights`, in whole points.
    pub fn score(&self, weights: &Weights) -> i32 {
        let terms = [
            (self.won, weights.won),
            (self.lost, weights.lost),
            (self.lord_fell, weights.lord_fell),
            (self.unit_fell, weights.unit_fell),
            (self.hp_lost, weights.hp_lost),
            (self.lord_hp_lost, weights.lord_hp_lost),
            (self.enemy_fell, weights.enemy_fell),
            (self.progress, weights.progress),
            (self.approach, weights.approach),
            (self.exposed, weights.exposed),
            (self.lord_exposed, weights.lord_exposed),
            (self.at_risk, weights.at_risk),
            (self.lord_at_risk, weights.lord_at_risk),
            (self.counter, weights.counter),
            (self.turns, weights.turns),
            (self.items, weights.items),
            (self.houses, weights.houses),
        ];
        let total: i64 = terms.iter().map(|&(n, w)| n * i64::from(w)).sum();
        i32::try_from(total.clamp(i32::MIN.into(), i32::MAX.into())).unwrap_or(0)
    }
}

/// Houses saved less houses burned so far.
fn houses(state: &BattleState) -> i64 {
    state
        .village()
        .map_or(0, |v| i64::from(v.saved()) - i64::from(v.lost()))
}

fn count<T>(items: impl Iterator<Item = T>) -> i64 {
    i64::try_from(items.count()).unwrap_or(i64::MAX)
}

/// [`Tally::progress`].
fn progress(start: &BattleState, end: &BattleState, memo: &Memo) -> i64 {
    match start.objective() {
        Objective::Rout { .. } => enemy_hp(start) - enemy_hp(end),
        Objective::DefeatUnit { unit, .. } => hp_of(start, unit) - hp_of(end, unit),
        Objective::Seize { pos, by_lord, .. } => {
            seize_distance(start, pos, by_lord, memo) - seize_distance(end, pos, by_lord, memo)
        }
        Objective::Escape { .. } | Objective::WayDown { .. } => {
            count(end.escaped().iter()) - count(start.escaped().iter())
        }
        Objective::Survive { .. } => 0,
    }
}

/// [`Tally::approach`].
fn approach(start: &BattleState, end: &BattleState, memo: &Memo) -> i64 {
    let (Some(mut before), Some(mut after)) = (Goals::of(start, memo), Goals::of(end, memo)) else {
        return 0;
    };
    let player = start
        .units()
        .iter()
        .filter(|u| u.faction == Faction::Player);
    player
        .filter_map(|u| {
            let from = before.distance(u, u.pos)?;
            if end.escaped().iter().any(|e| e.id == u.id) {
                return Some(from);
            }
            let now = end.unit(u.id)?;
            Some(from - after.distance(now, now.pos)?)
        })
        .sum()
}

// engine-friction: engine#2131, moves (game 1180 deletes it)
/// How far, walking, each tile is from the objective's goals (an enemy in
/// a rout, the boss, the tile to seize, the exit area's tiles; and a village's
/// standing houses), worked out once per movement type:
/// the engine's flow field, as the enemy AI walks ([`next_command`]),
/// kept in a [`Memo`] for the next state with the same goals.
struct Goals<'a> {
    state: &'a BattleState,
    targets: Vec<Pos>,
    fields: BTreeMap<u8, Rc<Grid<Option<u32>>>>,
    memo: &'a Memo,
}

impl<'a> Goals<'a> {
    /// The goals of `state`'s objective; `None` in a survive, or with none
    /// left.
    fn of(state: &'a BattleState, memo: &'a Memo) -> Option<Goals<'a>> {
        let goals: Vec<Pos> = match state.objective() {
            Objective::Rout { .. } => {
                let enemies = state.units().iter().filter(|u| u.faction == Faction::Enemy);
                enemies.map(|u| u.pos).collect()
            }
            Objective::DefeatUnit { unit, .. } => {
                state.unit(unit).map(|u| u.pos).into_iter().collect()
            }
            Objective::Seize { pos, .. } => vec![pos],
            Objective::Escape { area } | Objective::WayDown { area, .. } => {
                let tiles = state.map().tiles.positions();
                tiles.filter(|&p| area.contains(p)).collect()
            }
            Objective::Survive { .. } => Vec::new(),
        };
        // The houses still standing are goals too: a race to them (0313).
        let houses = state
            .village()
            .into_iter()
            .flat_map(trpg_core::Village::standing);
        let goals: Vec<Pos> = goals.into_iter().chain(houses).collect();
        (!goals.is_empty()).then(|| Goals {
            state,
            targets: goals,
            fields: BTreeMap::new(),
            memo,
        })
    }

    /// How far `unit` would walk from `pos` to the nearest goal (stepping
    /// onto a goal's tile is free); `None` if it can't get there.
    fn distance(&mut self, unit: &Unit, pos: Pos) -> Option<i64> {
        let movement = unit.movement_type(self.state.classes().get(&unit.class)?);
        let (state, goals, memo) = (self.state, &self.targets, self.memo);
        let field = self
            .fields
            .entry(movement.0)
            .or_insert_with(|| memo.field(state, movement, goals));
        field.get(pos).copied().flatten().map(i64::from)
    }
}

// engine-friction: engine#2131, moves (game 1180 deletes it)
/// [`Tally::exposed`] and the rest, apart and for the lords.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Danger {
    exposed: i64,
    lord_exposed: i64,
    at_risk: i64,
    lord_at_risk: i64,
    counter: i64,
}

// engine-friction: engine#2131, moves (game 1180 deletes it)
/// The danger the player's units stand in, in `state` ([`Tally::exposed`]).
fn danger(state: &BattleState, memo: &Memo) -> Danger {
    let threats = threats(state, memo);
    let mut out = Danger::default();
    // A lord left alone has nobody to wait for: where only the enemies'
    // fall wins, waiting can't, so its danger doesn't hold it back. Where
    // walking wins (an escape, a seize) or waiting does (a survive), it
    // still does (0518).
    let must_fight = matches!(
        state.objective(),
        Objective::Rout { .. } | Objective::DefeatUnit { .. }
    );
    let alone = must_fight
        && !state
            .units()
            .iter()
            .any(|u| u.faction == Faction::Player && !u.is_lord);
    for unit in state
        .units()
        .iter()
        .filter(|u| u.faction == Faction::Player)
    {
        let (mut expected, mut worst) = (0, 0);
        for (enemy, strikes) in &threats {
            if !strikes(unit.pos) {
                continue;
            }
            if let Some(forecast) = state.threat_forecast(*enemy, unit.id) {
                expected += expected_damage(&forecast.attacker);
                worst += i64::from(forecast.attacker_all_hit());
                let back = forecast.defender.as_ref().map_or(0, expected_damage) / 100;
                let enemy_hp = state.unit(*enemy).map_or(0, |e| i64::from(e.hp));
                out.counter += back.min(enemy_hp);
            }
        }
        let hp = i64::from(unit.hp);
        let exposed = (expected / 100).min(hp);
        // A standing unit has at least 1 HP.
        let at_risk = i64::from(worst >= hp);
        if unit.is_lord && alone {
        } else if unit.is_lord {
            out.lord_exposed += exposed;
            out.lord_at_risk += at_risk;
        } else {
            out.exposed += exposed;
            out.at_risk += at_risk;
        }
    }
    out
}

// engine-friction: engine#2131, moves (game 1180 deletes it)
/// An enemy, and whether it can strike a tile in its next phase.
type Threat<'a> = (UnitId, Box<dyn Fn(Pos) -> bool + 'a>);

// engine-friction: engine#2131, moves (game 1180 deletes it)
/// Each enemy of the player, and whether it can strike a tile in its next
/// phase: the danger zone, one enemy at a time, as the player sees it (one
/// that never moves only from its own tile), as `memo` keeps them.
fn threats<'a>(state: &BattleState, memo: &Memo) -> Vec<Threat<'a>> {
    let areas = memo.threats(state).into_iter();
    areas
        .map(|(id, area)| {
            let strikes: Box<dyn Fn(Pos) -> bool> = Box::new(move |at| area.contains(at));
            (id, strikes)
        })
        .collect()
}

/// The damage of `side`'s strikes if every one hits.
fn all_hit(side: &SideForecast) -> i64 {
    i64::from(side.all_hit())
}

/// The HP of the enemies on the map.
fn enemy_hp(state: &BattleState) -> i64 {
    let enemies = state.units().iter().filter(|u| u.faction == Faction::Enemy);
    enemies.map(|u| i64::from(u.hp)).sum()
}

/// Unit `id`'s HP, 0 once it has fallen.
fn hp_of(state: &BattleState, id: UnitId) -> i64 {
    state.unit(id).map_or(0, |u| i64::from(u.hp))
}

// engine-friction: engine#2131, moves (game 1180 deletes it)
/// How far the nearest player unit that may seize stands from `pos`,
/// walking (the flow field, as [`Tally::approach`] measures): as the crow
/// flies, a lord on `ch03`'s shore came "closer" to the scriptorium by
/// walking away from the causeway, and stayed there (0849). As the crow
/// flies only when none can walk there; 0 if there is none.
fn seize_distance(state: &BattleState, pos: Pos, by_lord: bool, memo: &Memo) -> i64 {
    let may_seize = |u: &&Unit| u.faction == Faction::Player && (u.is_lord || !by_lord);
    let mut goals = Goals {
        state,
        targets: vec![pos],
        fields: BTreeMap::new(),
        memo,
    };
    let units = || state.units().iter().filter(may_seize);
    let walking = units().filter_map(|u| goals.distance(u, u.pos)).min();
    walking
        .or_else(|| units().map(|u| i64::from(Pos::manhattan(u.pos, pos))).min())
        .unwrap_or(0)
}

/// A persona's scoring of a playout: its [`Weights`] over the
/// [`Tally`] from the decision's start. Personas play the Player phase,
/// so the side is always the player's.
///
/// It keeps the flow fields and threat areas it works out (`persona::memo`,
/// 0537), so one scoring is for one battle.
#[derive(Debug, Clone)]
pub struct Scoring {
    weights: Weights,
    memo: Rc<Memo>,
}

impl Scoring {
    /// Scoring by `weights`, with a memo of its own.
    pub fn new(weights: Weights) -> Self {
        Scoring {
            weights,
            memo: Rc::default(),
        }
    }
}

impl Evaluate<BattleState> for Scoring {
    fn score(&self, start: &BattleState, end: &BattleState, _: Phase) -> i32 {
        Tally::with_memo(start, end, &self.memo).score(&self.weights)
    }
}

/// The candidates a persona weighs, best-looking first ([`order`]). Like
/// [`Scoring`], it keeps what it works out, for one battle.
#[derive(Debug, Clone)]
pub struct PersonaOrder {
    /// The enemy AI's weights, for the baseline's own pick.
    pub ai: AiWeights,
    /// How many candidates the persona tries.
    pub cap: usize,
    memo: Rc<Memo>,
}

impl PersonaOrder {
    /// The order with `ai`'s pick, trying `cap` candidates, with a memo of
    /// its own.
    pub fn new(ai: AiWeights, cap: usize) -> Self {
        PersonaOrder {
            ai,
            cap,
            memo: Rc::default(),
        }
    }
}

impl Order<BattleState> for PersonaOrder {
    fn order(&mut self, state: &BattleState, commands: Vec<Command>) -> Vec<Command> {
        order_with(state, commands, &self.ai, self.cap, &self.memo)
    }
}

// engine-friction: engine#2148, moves (game 1180 deletes it)
/// `commands` (the legal commands of `state`) as a persona tries them:
///
/// 1. each unit's best attack (the most expected damage dealt, then the
///    least taken back, of every target, weapon, art and active and every
///    tile), the best first, so that every unit that can strike has a say
///    before any unit's second way of striking;
/// 2. the baseline's own pick ([`next_command`] with `ai`), so a persona
///    can always do what the enemy AI would, moves towards the enemy
///    included;
/// 3. the heals (an item used on, or a heal cast at, a wounded unit), the
///    most wounded first, one for each wounded unit and remedy (the same
///    Potion in two pack slots, or used by any unit in reach, is one heal),
///    from a healer's own tile if one can: else a wounded lord's heals fill
///    every place tried and no advance is ever weighed (0519);
/// 4. each ready unit's escape, once, on an escape map (0517), and its
///    seize on a seize map: in the rest the cap cut it, and a lord
///    standing on the tile never took it (0849);
/// 5. in a survive, each ready unit's cover, while an enemy can reach a
///    lord: waiting on the tile that keeps the most of those enemies off
///    the lord, the most first (0526);
/// 6. each ready unit's advance: waiting on the tile it can reach that is
///    nearest the objective's goals, walking (the engine's flow field), if that is
///    nearer than where it stands;
/// 7. each ready unit's hold: waiting on the tile it can reach that no
///    enemy can strike next phase (the danger zone), nearest the
///    objective's goals, if it isn't its advance; in a survive, which has
///    no goals, only for a unit in an enemy's reach, nearest where it
///    stands (ADR-0115, 0529);
/// 8. each unit's best attack on each of its other targets, the best
///    first: after every unit's move, so that units with several targets
///    each don't fill the places tried with blows and leave a sturdier
///    unit's advance out (0523);
/// 9. the other attacks: each other way of striking (weapon, art or
///    active) once, from its best tile, the best first;
/// 10. the rest in the legal order, but for its unit actions when no
///     enemy of the player is left on the map: a player with nothing left
///     to fear doesn't wander, it walks to the goal (0517);
/// 11. ending the phase last, in place of the last of the first `cap` if
///     there are that many, so the cap never cuts it.
///
/// `Equip` is dropped (an attack equips its weapon) and so is `Talk` (the
/// persona talks before it plans, [`PersonaBot`]).
pub fn order(
    state: &BattleState,
    commands: Vec<Command>,
    ai: &AiWeights,
    cap: usize,
) -> Vec<Command> {
    order_with(state, commands, ai, cap, &Memo::default())
}

/// [`order`], with the flow fields and threat areas `memo` keeps.
fn order_with(
    state: &BattleState,
    commands: Vec<Command>,
    ai: &AiWeights,
    cap: usize,
    memo: &Memo,
) -> Vec<Command> {
    let pick = next_command(state, ai).filter(|pick| {
        !matches!(
            pick,
            Command::EndPhase | Command::Equip { .. } | Command::Talk { .. }
        ) && commands.contains(pick)
    });
    let mut end_phase = false;
    let mut attacks = Vec::new();
    let mut heals = Vec::new();
    let mut escapes = Vec::new();
    let mut rest = Vec::new();
    let mut goals = Goals::of(state, memo);
    // Each unit's best advance yet: the unit, its distance, the command.
    let mut advances: Vec<(UnitId, i64, Command)> = Vec::new();
    // The same, among the tiles out of every enemy's reach.
    let threats = threats(state, memo);
    let safe = |at: Pos| !threats.iter().any(|(_, strikes)| strikes(at));
    let mut holds: Vec<(UnitId, i64, Command)> = Vec::new();
    let mut waits: Vec<(UnitId, Pos, Command)> = Vec::new();
    for command in commands {
        match &command {
            Command::Equip { .. } | Command::Talk { .. } | Command::SetMount { .. } => {}
            Command::EndPhase => end_phase = true,
            Command::Act {
                unit, dest, action, ..
            } => {
                if let Ok(preview) = state.preview_attack(*unit, *dest, action) {
                    let forecast = preview.forecast;
                    let taken = forecast.defender.as_ref().map_or(0, expected_damage);
                    attacks.push(((expected_damage(&forecast.attacker), -taken), command));
                } else if let Some((missing, heal)) = heal_need(state, *unit, *dest, action) {
                    let moves = state.unit(*unit).is_some_and(|u| u.pos != *dest);
                    heals.push(((missing, !moves), heal, command));
                } else if matches!(action, UnitAction::Escape | UnitAction::Seize) {
                    escapes.push(command);
                } else {
                    if *action == UnitAction::Wait {
                        waits.push((*unit, *dest, command.clone()));
                        if let Some(goals) = goals.as_mut() {
                            advance(state, goals, *unit, *dest, &command, &mut advances);
                        }
                        if safe(*dest) {
                            let goals = goals.as_mut();
                            hold(state, goals, &safe, *unit, *dest, &command, &mut holds);
                        }
                    }
                    rest.push(command);
                }
            }
            Command::MoveAfter { .. } => rest.push(command),
        }
    }
    attacks.sort_by_key(|a| Reverse(a.0));
    heals.sort_by_key(|h| Reverse(h.0));
    let mut healed: Vec<Heal> = Vec::new();
    heals.retain(|(_, heal, _)| {
        let first = !healed.contains(heal);
        if first {
            healed.push(heal.clone());
        }
        first
    });
    let (mut out, targets, others) = split_attacks(attacks.into_iter().map(|(_, c)| c));
    // Only the baseline's pick can be in two of the lists.
    let pick = pick.filter(|pick| !out.contains(pick));
    let not_pick = |c: &Command| pick.as_ref() != Some(c);
    out.extend(pick.clone());
    out.extend(heals.into_iter().map(|(_, _, c)| c).filter(not_pick));
    out.extend(
        once_per_action(escapes.into_iter())
            .into_iter()
            .filter(not_pick),
    );
    let covers = covers(state, &threats, waits);
    let advances: Vec<Command> = advances
        .into_iter()
        .map(|(_, _, c)| c)
        .filter(|c| !covers.contains(c))
        .collect();
    let holds: Vec<Command> = holds
        .into_iter()
        .map(|(_, _, c)| c)
        .filter(|c| !advances.contains(c) && !covers.contains(c))
        .collect();
    let not_listed = |c: &Command| {
        not_pick(c) && !covers.contains(c) && !advances.contains(c) && !holds.contains(c)
    };
    out.extend(covers.iter().filter(|c| not_pick(c)).cloned());
    out.extend(advances.iter().filter(|c| not_pick(c)).cloned());
    out.extend(holds.iter().filter(|c| not_pick(c)).cloned());
    out.extend(targets.into_iter().filter(not_pick));
    out.extend(others.into_iter().filter(not_pick));
    let foes = state
        .units()
        .iter()
        .any(|u| u.faction.is_hostile_to(Faction::Player));
    let wanders = |c: &Command| !foes && matches!(c, Command::Act { .. });
    out.extend(rest.into_iter().filter(|c| not_listed(c) && !wanders(c)));
    if end_phase {
        out.truncate(cap.max(1) - 1);
        out.push(Command::EndPhase);
    }
    out
}

// engine-friction: engine#2148, moves (game 1180 deletes it)
/// `attacks`, best first, as [`order`] tries them: each unit's best
/// attack; each unit's best attack on each of its other targets; each
/// other way of striking, once.
///
/// A unit's other targets wait for every unit's move, or three units with
/// three targets each fill the places tried and no unit's advance is ever
/// weighed (0523).
fn split_attacks(
    attacks: impl Iterator<Item = Command>,
) -> (Vec<Command>, Vec<Command>, Vec<Command>) {
    let mut struck: Vec<(UnitId, Option<UnitId>)> = Vec::new();
    let (firsts, others): (Vec<Command>, Vec<Command>) =
        once_per_action(attacks).into_iter().partition(|c| {
            let key = attack_key(c);
            let first = !struck.contains(&key);
            struck.push(key);
            first
        });
    let mut units: Vec<UnitId> = Vec::new();
    let (best, targets) = firsts.into_iter().partition(|c| {
        let unit = attack_key(c).0;
        let first = !units.contains(&unit);
        units.push(unit);
        first
    });
    (best, targets, others)
}

// engine-friction: engine#2132, moves (game 1180 deletes it)
/// Each ready unit's cover, the most covering first: of `waits` (each
/// unit waiting on each tile it can reach), the one that keeps the most
/// enemies off the lords they can strike now, their reach worked out again
/// with the unit standing there, if it keeps any off: a unit in the
/// doorway they must come through. Of two alike, the one nearer the lord:
/// in the doorway, not on the quay in front of it, where more can strike
/// it. A lord isn't its own cover, and an enemy that never moves can't be
/// kept off.
///
/// Only in a survive: without it a hold, which has no goals to advance on,
/// weighed only attacks, and no unit ever stood in the door between the
/// lead and the enemy that killed it (0526). Where there are goals, the
/// advances and holds are the units' moves, and covers before them filled
/// the places tried: Normal won `ch02` with nobody dying 13 to 18
/// times in 100 less.
fn covers(
    state: &BattleState,
    threats: &[Threat<'_>],
    waits: Vec<(UnitId, Pos, Command)>,
) -> Vec<Command> {
    if !matches!(state.objective(), Objective::Survive { .. }) {
        return Vec::new();
    }
    // Each lord in reach, and the enemies that move and can strike it.
    let lords: Vec<(Pos, Vec<&Threat<'_>>)> = state
        .units()
        .iter()
        .filter(|u| u.faction == Faction::Player && u.is_lord)
        .map(|lord| {
            let moves = |id: UnitId| {
                state
                    .unit(id)
                    .is_some_and(|e| e.ai != AiBehavior::Stationary)
            };
            let foes = threats
                .iter()
                .filter(|(id, strikes)| moves(*id) && strikes(lord.pos));
            (lord.pos, foes.collect::<Vec<_>>())
        })
        .filter(|(_, foes)| !foes.is_empty())
        .collect();
    let mut units = state.units().to_vec();
    // Each unit's best yet: the enemies kept off, the tile's distance to
    // the nearest lord, the command.
    let mut best: Vec<(usize, u32, UnitId, Command)> = Vec::new();
    for (id, dest, command) in waits {
        let Some(at) = units.iter().position(|u| u.id == id && !u.is_lord) else {
            continue;
        };
        // A tile none of them can step on can't keep them off.
        let in_way = |(_, foes): &(Pos, Vec<&Threat<'_>>)| foes.iter().any(|(_, s)| s(dest));
        if !lords.iter().any(in_way) {
            continue;
        }
        let from = std::mem::replace(&mut units[at].pos, dest);
        let reaches = |enemy: UnitId, lord: Pos| {
            let Some(e) = state.unit(enemy) else {
                return false;
            };
            let ranges = state.threat_ranges(e);
            let (map, terrain, classes) = (state.map(), state.terrain(), state.classes());
            threat_area(map, terrain, classes, &units, enemy, &ranges)
                .is_ok_and(|area| area.contains(lord))
        };
        let kept_off: usize = lords
            .iter()
            .map(|(lord, foes)| foes.iter().filter(|(e, _)| !reaches(*e, *lord)).count())
            .sum();
        units[at].pos = from;
        let near = lords
            .iter()
            .map(|(lord, _)| Pos::manhattan(*lord, dest))
            .min();
        let near = near.unwrap_or(u32::MAX);
        match best.iter_mut().find(|b| b.2 == id) {
            Some(b) if (kept_off, Reverse(near)) > (b.0, Reverse(b.1)) => {
                *b = (kept_off, near, id, command);
            }
            None if kept_off > 0 => best.push((kept_off, near, id, command)),
            _ => {}
        }
    }
    best.sort_by_key(|b| (Reverse(b.0), b.1));
    best.into_iter().map(|(_, _, _, c)| c).collect()
}

// engine-friction: engine#2132, moves (game 1180 deletes it)
/// Keeps `command` (unit `id` waiting on `dest`, a tile out of every
/// enemy's reach) in `holds` if it is the unit's nearest yet to the
/// goals. With no goals (a survive), nearest where the unit stands, and
/// only for a unit standing where an enemy can strike it: a hold is its
/// way out of reach.
///
/// Without that a wounded unit in a survive had no way out to try but a
/// potion, a cover, or the enemy AI's own charge: Hardcore left units in
/// reach that its scoring knew could fall (Chapter 5, 35 of its 58 deaths
/// over 100 tries) and drank every potion it had (0529, ADR-0115).
fn hold(
    state: &BattleState,
    goals: Option<&mut Goals<'_>>,
    safe: &dyn Fn(Pos) -> bool,
    id: UnitId,
    dest: Pos,
    command: &Command,
    holds: &mut Vec<(UnitId, i64, Command)>,
) {
    let Some(unit) = state.unit(id) else {
        return;
    };
    let there = match goals {
        Some(goals) => goals.distance(unit, dest),
        None => (!safe(unit.pos)).then(|| i64::from(Pos::manhattan(unit.pos, dest))),
    };
    let Some(there) = there else {
        return;
    };
    match holds.iter_mut().find(|h| h.0 == id) {
        Some(best) if there < best.1 => *best = (id, there, command.clone()),
        Some(_) => {}
        None => holds.push((id, there, command.clone())),
    }
}

/// The unit acting and the unit it strikes, of an attack.
fn attack_key(command: &Command) -> (UnitId, Option<UnitId>) {
    match command {
        Command::Act {
            unit,
            action: UnitAction::Attack { target, .. },
            ..
        }
        | Command::Act {
            unit,
            action:
                UnitAction::Cast {
                    target: CastTarget::Unit(target),
                    ..
                },
            ..
        } => (*unit, Some(*target)),
        Command::Act { unit, .. } => (*unit, None),
        _ => (UnitId(0), None),
    }
}

// engine-friction: engine#2132, moves (game 1180 deletes it)
/// Keeps `command` (unit `id` waiting on `dest`) in `advances` if it is
/// the unit's nearest yet to the goals and nearer than its own tile.
fn advance(
    state: &BattleState,
    goals: &mut Goals<'_>,
    id: UnitId,
    dest: Pos,
    command: &Command,
    advances: &mut Vec<(UnitId, i64, Command)>,
) {
    let Some(unit) = state.unit(id) else {
        return;
    };
    let (Some(here), Some(there)) = (goals.distance(unit, unit.pos), goals.distance(unit, dest))
    else {
        return;
    };
    match advances.iter_mut().find(|a| a.0 == id) {
        Some(best) if there < best.1 => *best = (id, there, command.clone()),
        None if there < here => advances.push((id, there, command.clone())),
        _ => {}
    }
}

/// The expected damage of `side`'s strikes, in hundredths of an HP.
fn expected_damage(side: &SideForecast) -> i64 {
    all_hit(side) * i64::from(side.hit)
}

/// Who a heal is for and what it uses: the pack's item or the spell. Two
/// heals alike but for the healer (or the pack slot) are one to a persona.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Heal {
    Item(UnitId, ItemId),
    Spell(UnitId, SpellId),
}

/// The HP its target is missing, and the [`Heal`], if `action` is a heal:
/// an item used on, or a heal spell cast at, a wounded unit.
fn heal_need(
    state: &BattleState,
    unit: UnitId,
    dest: Pos,
    action: &UnitAction,
) -> Option<(i64, Heal)> {
    let heal = match action {
        UnitAction::UseItem { pack_index, target } => {
            Heal::Item(*target, state.pack().items.get(*pack_index)?.clone())
        }
        UnitAction::Cast {
            spell,
            target: CastTarget::Unit(target),
            ..
        } if state.preview_heal(unit, dest, action).is_some() => {
            Heal::Spell(*target, spell.clone())
        }
        _ => return None,
    };
    let (Heal::Item(target, _) | Heal::Spell(target, _)) = &heal;
    let target = state.unit(*target)?;
    let missing = i64::from(target.stats.hp - target.hp);
    (missing > 0).then_some((missing, heal))
}

// engine-friction: engine#2132, moves (game 1180 deletes it)
/// `commands` with only the first `Act` of each unit and action kept.
fn once_per_action(commands: impl Iterator<Item = Command>) -> Vec<Command> {
    let mut seen: Vec<(UnitId, UnitAction)> = Vec::new();
    commands
        .filter(|command| match command {
            Command::Act { unit, action, .. } => {
                let key = (*unit, action.clone());
                let new = !seen.contains(&key);
                if new {
                    seen.push(key);
                }
                new
            }
            _ => true,
        })
        .collect()
}

/// A persona playing the Player phase: the engine's [`TurnPlan`] with the
/// persona's order and scoring.
///
/// Talking costs nothing (the unit can still act), so before planning it
/// issues each talk it can, once per battle (each pair of units once,
/// whichever starts it).
pub struct PersonaBot {
    plan: TurnPlan<PersonaOrder, Scoring>,
    talked: Vec<(UnitId, UnitId)>,
}

impl PersonaBot {
    /// `persona` for the try of `seed`, its order taking the enemy AI's
    /// own pick with `ai`'s weights.
    pub fn new(persona: &Persona, ai: AiWeights, seed: u64) -> Self {
        let cap = usize::try_from(persona.settings.candidates).unwrap_or(usize::MAX);
        // The order and the scoring ask for the same fields and areas.
        let memo = Rc::new(Memo::default());
        let order = PersonaOrder {
            ai,
            cap,
            memo: Rc::clone(&memo),
        };
        let scoring = Scoring {
            weights: persona.weights,
            memo,
        };
        PersonaBot {
            plan: TurnPlan::new(order, scoring, persona.settings, bot_seed(seed)),
            talked: Vec::new(),
        }
    }

    /// A talk between two units that haven't talked yet (either way
    /// round), if one is legal now.
    fn talk(&mut self, state: &BattleState) -> Option<Command> {
        let talked = |a: UnitId, b: UnitId| self.talked.iter().any(|&p| p == (a, b) || p == (b, a));
        let talk = legal_commands(state)
            .into_iter()
            .find(|c| matches!(c, Command::Talk { unit, target, .. } if !talked(*unit, *target)))?;
        if let Command::Talk { unit, target, .. } = talk {
            self.talked.push((unit, target));
        }
        Some(talk)
    }
}

impl Bot<BattleState> for PersonaBot {
    fn choose(&mut self, state: &BattleState) -> Command {
        match self.talk(state) {
            Some(talk) => talk,
            None => self.plan.choose(state),
        }
    }
}

#[cfg(test)]
mod tests;
