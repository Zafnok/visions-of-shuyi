//! The battle on the engine's playtest runner (ticket 0506): what a try
//! measures ([`BattleMeasure`]), who plays ([`BattleEntrant`]: the
//! baseline and the personas) and what they should achieve ([`Targets`],
//! `crates/bots/targets.ron`, turned into the engine's [`Check`]s for a
//! battle's tier). Playing the tries, judging them and the table are the
//! engine's (`shuyi_core::bots::playtest`).

use std::collections::{BTreeMap, HashMap};

use serde::Deserialize;
use shuyi_core::bots::playtest::{Band, Check, Condition, Entrant, Measure, Measures, Want};
use shuyi_core::prelude::{Bot, Report};
use trpg_core::{
    AiWeights, BattleDef, BattleKind, BattleSetup, BattleState, Command, Difficulty, Event,
    GameMode, Objective, Outcome, Phase, UnitId,
};

use crate::{BaselineBot, BattleMeasures, Persona, PersonaBot, line_of};

/// A battle as the runner plays it: its armies, each in both game modes
/// (the army a mode fields may differ), every try reseeding one. One army,
/// or one per line of the bots' recorded wins (ticket 0531): a try with
/// seed `s` fields army [`line_of`]`(s, armies)`.
#[derive(Debug, Clone)]
pub struct BattleStage {
    /// Each army, line 1's first; never empty.
    armies: Vec<StageArmy>,
}

/// One army of a [`BattleStage`]: the battle as it fields it in each mode.
#[derive(Debug, Clone, PartialEq)]
pub struct StageArmy {
    /// The battle in Classic.
    pub classic: BattleSetup,
    /// The battle in Casual.
    pub casual: BattleSetup,
}

impl StageArmy {
    /// The battle in `mode`.
    pub fn setup(&self, mode: GameMode) -> &BattleSetup {
        match mode {
            GameMode::Classic => &self.classic,
            GameMode::Casual => &self.casual,
        }
    }
}

impl BattleStage {
    /// The battle with one army, `classic` and `casual`.
    pub fn new(classic: BattleSetup, casual: BattleSetup) -> Self {
        Self::of_lines(StageArmy { classic, casual }, Vec::new())
    }

    /// The battle with `first`'s army and `others`', a line each.
    pub fn of_lines(first: StageArmy, others: Vec<StageArmy>) -> Self {
        let mut armies = vec![first];
        armies.extend(others);
        Self { armies }
    }

    /// Its armies, line 1's first.
    pub fn armies(&self) -> &[StageArmy] {
        &self.armies
    }

    /// The battle in `mode` with the first army.
    pub fn setup(&self, mode: GameMode) -> &BattleSetup {
        self.armies[0].setup(mode)
    }

    /// The battle in `mode` as the try with seed `seed` fields it.
    pub fn setup_for(&self, mode: GameMode, seed: u64) -> &BattleSetup {
        self.armies[line_of(seed, self.armies.len())].setup(mode)
    }
}

/// Who plays the Player phase.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Player {
    /// The enemy AI on the player's side ([`BaselineBot`]).
    Baseline,
    /// A persona ([`PersonaBot`]).
    Persona(Persona),
}

/// One named player of a battle for the engine's runner: its mode, its bot
/// for the Player phase, and the enemy AI for every other phase.
#[derive(Debug, Clone)]
pub struct BattleEntrant {
    name: String,
    mode: GameMode,
    player: Player,
    ai: AiWeights,
    /// Every unit's name and whether it is a lord, reinforcements included.
    cast: BTreeMap<UnitId, (String, bool)>,
    /// The measures of a try before its first command.
    start: BattleMeasures,
}

impl BattleEntrant {
    /// `player`, called `name`, playing `stage` in `mode`, the enemy AI
    /// (and the baseline) scoring with `ai`.
    pub fn new(
        name: impl Into<String>,
        mode: GameMode,
        player: Player,
        ai: AiWeights,
        stage: &BattleStage,
    ) -> Self {
        let (first, _) = BattleState::new(stage.setup(mode).clone());
        let waiting = first.reinforcements().iter().map(|r| &r.unit);
        // Every army's units: the lines field the same characters, but a
        // line may have lost one.
        let others: Vec<BattleState> = stage.armies()[1..]
            .iter()
            .map(|a| BattleState::new(a.setup(mode).clone()).0)
            .collect();
        let theirs = others.iter().flat_map(BattleState::units);
        let cast = first.units().iter().chain(waiting).chain(theirs);
        BattleEntrant {
            name: name.into(),
            mode,
            player,
            ai,
            cast: cast.map(|u| (u.id, (u.name.clone(), u.is_lord))).collect(),
            start: BattleMeasures::new(&first),
        }
    }

    /// A persona, playing in its own mode.
    pub fn persona(
        name: impl Into<String>,
        persona: Persona,
        ai: AiWeights,
        stage: &BattleStage,
    ) -> Self {
        Self::new(name, persona.mode, Player::Persona(persona), ai, stage)
    }

    /// The mode it plays in.
    pub fn mode(&self) -> GameMode {
        self.mode
    }
}

impl Entrant<BattleStage, BattleState> for BattleEntrant {
    fn name(&self) -> &str {
        &self.name
    }

    fn start(&self, stage: &BattleStage, seed: u64) -> BattleState {
        let mut setup = stage.setup_for(self.mode, seed).clone();
        setup.seed = seed;
        BattleState::new(setup).0
    }

    fn bots(&self, seed: u64) -> Vec<(Phase, Box<dyn Bot<BattleState>>)> {
        let player: Box<dyn Bot<BattleState>> = match &self.player {
            Player::Baseline => Box::new(BaselineBot::new(self.ai)),
            Player::Persona(persona) => Box::new(PersonaBot::new(persona, self.ai, seed)),
        };
        vec![
            (Phase::Player, player),
            (Phase::Enemy, Box::new(BaselineBot::new(self.ai))),
            (Phase::Beast, Box::new(BaselineBot::new(self.ai))),
            (Phase::Other, Box::new(BaselineBot::new(self.ai))),
        ]
    }

    fn measure(&self) -> Box<dyn Measure<BattleState>> {
        Box::new(BattleMeasure {
            measures: self.start.clone(),
            cast: self.cast.clone(),
            mode: self.mode,
        })
    }
}

/// A try's [`BattleMeasures`] as the engine's named measures:
///
/// - `won`: 1 if the battle was won, else 0;
/// - `lord fell`: 1 if a lord fell, else 0;
/// - `deaths` and `retreats`: the player units that fell, as deaths in
///   Classic and retreats in Casual (the other is 0);
/// - `items`: battle-pack items the player's units used;
/// - `turns`: the last turn played (the turn cap if that stopped it);
/// - for each player unit that fell, `fell <name>` (1) and `fell <name>
///   turn` (the turn it fell on);
/// - for each player unit, what it did (ticket 0527): `dealt <name>` (HP
///   taken off enemies), `kills <name>` (enemies felled), `exp <name>`
///   (unit EXP gained) and `levels <name>` (levels gained); a measure that
///   is 0 is left out, as [`unit_measure`] reads it.
pub struct BattleMeasure {
    measures: BattleMeasures,
    cast: BTreeMap<UnitId, (String, bool)>,
    mode: GameMode,
}

impl Measure<BattleState> for BattleMeasure {
    fn observe(&mut self, state: &BattleState, _: &Command, events: &[Event]) {
        self.measures.observe(state, events);
    }

    fn finish(self: Box<Self>, report: &Report<BattleState>, _: &BattleState) -> Measures {
        let m = &self.measures;
        let fallen = i64::try_from(m.player_fallen.len()).unwrap_or(i64::MAX);
        // The cap stops a try as the turn after it starts: the last played
        // is the one before.
        let stopped = u32::from(report.outcome.is_none());
        let mut out = Measures::from([
            (
                "won".to_owned(),
                i64::from(m.outcome == Some(Outcome::Victory)),
            ),
            ("items".to_owned(), i64::from(m.items_total())),
            (
                "turns".to_owned(),
                i64::from(m.turns.saturating_sub(stopped)),
            ),
            (
                "deaths".to_owned(),
                if self.mode == GameMode::Classic {
                    fallen
                } else {
                    0
                },
            ),
            (
                "retreats".to_owned(),
                if self.mode == GameMode::Casual {
                    fallen
                } else {
                    0
                },
            ),
        ]);
        let mut lord_fell = false;
        for &(id, turn) in &m.player_fallen {
            let (name, lord) = self
                .cast
                .get(&id)
                .cloned()
                .unwrap_or_else(|| (format!("unit {}", id.0), false));
            lord_fell |= lord;
            out.insert(format!("fell {name}"), 1);
            out.insert(format!("fell {name} turn"), i64::from(turn));
        }
        out.insert("lord fell".to_owned(), i64::from(lord_fell));
        for (id, tally) in &m.units {
            let name = self
                .cast
                .get(id)
                .map_or_else(|| format!("unit {}", id.0), |(name, _)| name.clone());
            let counts = [
                (UNIT_DEALT, tally.dealt),
                (UNIT_KILLS, tally.kills),
                (UNIT_EXP, tally.exp),
                (UNIT_LEVELS, tally.levels),
            ];
            for (what, n) in counts.into_iter().filter(|&(_, n)| n > 0) {
                out.insert(format!("{what} {name}"), i64::from(n));
            }
        }
        out
    }
}

/// The per-unit measures' names (ticket 0527), before the unit's name:
/// `dealt Aske`.
pub const UNIT_DEALT: &str = "dealt";
/// See [`UNIT_DEALT`].
pub const UNIT_KILLS: &str = "kills";
/// See [`UNIT_DEALT`].
pub const UNIT_EXP: &str = "exp";
/// See [`UNIT_DEALT`].
pub const UNIT_LEVELS: &str = "levels";

/// Unit `name`'s measure `what` (one of [`UNIT_DEALT`] and the others) in
/// a try's `measures`: 0 when it is left out.
pub fn unit_measure(measures: &Measures, what: &str, name: &str) -> i64 {
    measures
        .get(&format!("{what} {name}"))
        .copied()
        .unwrap_or(0)
}

// engine-friction: engine#2148, moves (game 1180 deletes it)
/// What the personas should achieve (`docs/design/playtest-bots.md`), as
/// `targets.ron` holds it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Targets {
    /// What makes a try a success, per persona.
    pub success: BTreeMap<String, Vec<Condition>>,
    /// The band of successes wanted, per tier and persona.
    pub bands: HashMap<Difficulty, BTreeMap<String, Band>>,
    /// A skirmish's bands, per tier and persona; a tier it doesn't list has
    /// [`bands`](Self::bands)' (Nick, ticket 0510).
    pub skirmish_bands: HashMap<Difficulty, BTreeMap<String, Band>>,
    /// A hold's bands (a story battle or side quest won by surviving), per
    /// tier and persona, over [`bands`](Self::bands)': a persona it doesn't
    /// list keeps those (Nick, ticket 0851). A skirmish keeps its own.
    #[serde(default)]
    pub hold_bands: HashMap<Difficulty, BTreeMap<String, Band>>,
    /// The share of successes under which the change is blocked, per
    /// persona that has one.
    pub floors: BTreeMap<String, u32>,
    /// A persona whose median of a measure must be lower than another's.
    pub faster: Faster,
}

// engine-friction: engine#2129, moves (game 1180 deletes it)
/// [`Targets::faster`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Faster {
    /// The persona that should be faster.
    pub entrant: String,
    /// The persona it is compared with.
    pub than: String,
    /// The measure.
    pub measure: String,
    /// The tries both medians are taken over.
    pub among: Vec<Condition>,
}

impl Targets {
    /// Reads `targets.ron`.
    pub fn from_ron(text: &str) -> Result<Targets, String> {
        ron::from_str(text).map_err(|e| format!("targets: {e}"))
    }

    // engine-friction: engine#2148, moves (game 1180 deletes it)
    /// The checks of a battle of `tier` played by `entrants`: each one's
    /// success band, with its floor, then the faster check when both of its
    /// personas play. An entrant with no target (the baseline) gets none.
    pub fn checks(&self, tier: Difficulty, entrants: &[&str]) -> Vec<Check> {
        self.checks_with(self.bands.get(&tier), true, entrants)
    }

    // engine-friction: engine#2148, moves (game 1180 deletes it)
    /// [`checks`](Self::checks) for a battle of `kind`, a hold or not
    /// ([`is_hold`]): a skirmish is judged by its own bands, and any other
    /// hold by its own where it has them. A hold lasts its turns however it
    /// is played, so it has no faster check (*the agent's reading*, 0851).
    pub fn checks_of(
        &self,
        tier: Difficulty,
        kind: BattleKind,
        hold: bool,
        entrants: &[&str],
    ) -> Vec<Check> {
        let skirmish = matches!(kind, BattleKind::FixedSkirmish | BattleKind::RandomSkirmish);
        let own = self.skirmish_bands.get(&tier).filter(|_| skirmish);
        let mut bands = own.or_else(|| self.bands.get(&tier)).cloned();
        let hold_bands = self.hold_bands.get(&tier).filter(|_| hold && own.is_none());
        if let (Some(bands), Some(over)) = (&mut bands, hold_bands) {
            bands.extend(over.iter().map(|(name, band)| (name.clone(), *band)));
        }
        self.checks_with(bands.as_ref(), !hold, entrants)
    }

    // engine-friction: engine#2148, moves (game 1180 deletes it)
    fn checks_with(
        &self,
        bands: Option<&BTreeMap<String, Band>>,
        faster_check: bool,
        entrants: &[&str],
    ) -> Vec<Check> {
        let mut checks: Vec<Check> = entrants
            .iter()
            .filter_map(|&name| {
                Some(
                    Check::rate(name, self.success.get(name)?.clone(), *bands?.get(name)?)
                        .with_floor(self.floors.get(name).copied()),
                )
            })
            .collect();
        let faster = &self.faster;
        let both =
            entrants.contains(&faster.entrant.as_str()) && entrants.contains(&faster.than.as_str());
        if faster_check && both {
            checks.push(
                Check::median(&faster.entrant, &faster.measure, Want::Lower, &faster.than)
                    .with_among(faster.among.clone()),
            );
        }
        checks
    }
}

/// Whether `def` is a hold: a battle won by surviving its turns.
pub fn is_hold(def: &BattleDef) -> bool {
    matches!(def.objective, Objective::Survive { .. })
}

#[cfg(test)]
mod tests;
