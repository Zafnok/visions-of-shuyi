# Playtest bots: player types, targets, autobalancing

Decided: 2026-09-30
Source: ticket 0033

## Nick's words

Original idea (before the ticket):

> "the casual is able to clear (assuming they play on casual mode) with
> probably some fallen units (which will come back since they play on casual
> mode). The normal player probably clears with none but takes a while and
> uses many consumables and the hardcore can clear quickly without many
> consumables used"

Also decided before the ticket: **bots never use rewind.**

Answers:

> **Q1–Q3** "1A 2A 3A but give statistics on how many units died/retreated
> for each epoch and attempt..."
>
> **Q4** "I'm thinking maybe 60% winrate is good enough... no consequences
> for death means it should still be a bit tight for the player... the # of
> deaths does not influence bot at all"
>
> **Q5** "nobody dying in 5/10 with max 3 items used"
>
> **Q6** "nobody dying in 3/10 with max 1 item used"
>
> "also -- we should ensure that we can backwards infer the level of
> difficulty onto a skirmish from these results if at all possible. Meaning, I
> tell you I want a skirmish on grid 10,10 of open world map that's lv35
> scaled difficulty, made up of a mix of units, you can generate one meeting
> that. Or a skirmish on grid 13,13 lv40 scaled difficulty showing up in ch2
> only made up wholly of mages, you can generate one for that."
>
> **Floor or band** "band"
>
> **Hardcore speed** "the point of automated balancing is I don't want to
> manually do this stuff.... so if there is a way to make it so hardcore
> player is able to do it much better then that's ok..."
>
> "also I realized.. I guess hardcore should play better than normal, and we
> don't have a fixed hard mode yet. So I think maybe hardcore should have a
> 50% WR too but it's more for seeing where veterans would end up"
>
> **Q7** "B to start, maybe C later" (targets per map tier; per-battle
> overrides maybe later)
>
> **Q8** "A" (no bot knows about surprise reinforcements)
>
> **Q9** "C - but autobalancing should mean this never happens. I will tell
> you I think the map is empty and I want a skirmish on this part of the grid
> and you will put one that makes sense for the lv I think of."
>
> **Q10** (which army the bots bring to a generated skirmish) "if I tell you
> put a lv35 battle here that means a lv35 battle...?"
>
> **Q11** (what autobalancing may change) "C for random skirmishes, A for
> fixed skirmishes (ie side quests)"

## The three player types

A **try** is one play of a battle from its first turn with fresh luck. A bot
plays each try once, never rewinds and never restarts (Nick, Q3: first try
only).

| Bot | Plays in | What it cares about while playing | A try is a **success** when… |
| --- | -------- | --------------------------------- | ---------------------------- |
| **Casual** | Casual mode | Winning and keeping the lord alive. **Other units falling doesn't matter to it at all** (Nick: "the # of deaths does not influence bot at all"). | it wins |
| **Normal** | Classic mode | Nobody dying. Spends items when that helps; doesn't hurry. | it wins, **nobody dies**, and it used **at most 3 items** |
| **Hardcore** | Classic mode | Nobody dying, few turns, few items. **Plays better than Normal** (a bigger thinking budget). It stands in for veterans, since there is no Hard mode yet. | it wins, **nobody dies**, and it used **at most 1 item** |

"Items" means consumables used by player units (Vulneraries, antidotes, …),
counted per try.

## Targets: a band per map tier

Each bot's **success rate** over many tries (100 by default) must land in a
band. Below the band = too hard (✗); above it = too easy (⚠). Nick picked
bands over floors because a battle "should still be a bit tight" even in
Casual mode.

Bands depend on the map's tier (the same tier that sets rewind charges,
`death-and-difficulty.md`). Nick fixed the **Normal tier** row; the other rows
are *Claude's starting values, tunable*, and per-battle overrides may come
later (Nick: "maybe C later").

| Map tier | Casual | Normal | Hardcore |
| -------- | ------ | ------ | -------- |
| Easy (e.g. random skirmishes) | 45–70% | 65–90% | 65–90% |
| **Normal** | 30–55% | **50**–75% | **50**–75% |
| Hard | 25–50% | 40–65% | 40–65% |
| Finale | 20–45% | 35–60% | 35–60% |

The lower edges on the Normal row for Normal and Hardcore are Nick's (5/10,
and Hardcore raised from 3/10 to 50%). The upper edges (+25 points) are
*Claude's starting values, tunable*.

**Casual's band is the Casual bot's, not a casual player's** (Nick,
2026-10-22, ticket 0506). Nick first set Casual's Normal row at 60–85%.
Once the bots played, the Casual bot turned out a weaker player than
Normal and Hardcore, as designed (it plans less and strays more), and
Nick kept it weaker: "a weaker player would naturally have a lower band
than a hardcore player who thinks more ... probably the band *should* be
low here for a casual bot, not bc we wanna punish noobs but bc if we make
the bot different it's not a casual player and thus have no persona for
one... we just have to read 30% as acceptable or whatever band number you
project we should aim for for a noob". The bot also never rewinds, where a
casual player has the map's rewind charges. So every Casual band is the
first one shifted down 30 points (*Claude's starting values, tunable*;
Nick's earlier row was 60–85 / 75–100 / 55–80 / 50–75). The floor that
blocks a change stays at 20%.

**Skirmishes have their own bands** (Nick, 2026-11-01, ticket 0510). The
first generated lv 35 battle lasted about 3 turns: the Casual bot won 95 of
100 tries while Normal finished with nobody dead in 55 and Hardcore in 70.
Casual only has to win, and in so short a fight making the enemies stronger
only stopped the others keeping everyone alive. Asked what a skirmish should
aim for, Nick picked a Casual band of its own, as in Fire Emblem Sacred
Stones, where a newer player almost always wins a side fight and keeping
everyone alive is the real test, and added: "normal and HC can also be
slightly easier for skirmishes".

| Skirmish tier | Casual | Normal | Hardcore |
| ------------- | ------ | ------ | -------- |
| Easy | 70–100% | 70–95% | 70–95% |
| Normal | 70–100% | 55–80% | 55–80% |

*Claude's starting values, tunable*: Casual's numbers, and "slightly easier"
as 5 points. Every fixed and random skirmish uses this table; a skirmish of
a higher tier keeps the table above, as do story battles and side quests.

**Holds have their own Casual band** (Nick, 2026-11-08, ticket 0851). A
hold is a battle won by surviving its turns (the Survive objective;
Chapter 5's Envoy's House is the first). The Casual bot guards only the
lead, who can wait out a hold indoors while the others fall, so as first
built it won 80–86% of Chapter 5's tries while Normal and Hardcore were in
their bands; every change that made it lose got companions killed first.
Asked which Casual target a hold should have, Nick answered:

> "lower band by a bit but also make harder. maybe for casual we can aim
> for 40-70% band which would also necessitate making it harder"

| Hold tier | Casual | Normal | Hardcore |
| --------- | ------ | ------ | -------- |
| Easy | 55–85% | as the tier's row | as the tier's row |
| **Normal** | **40–70%** | as the tier's row | as the tier's row |
| Hard | 35–65% | as the tier's row | as the tier's row |
| Finale | 30–60% | as the tier's row | as the tier's row |

Nick fixed the Normal row; the others move the same way (+10 and +15
points), *Claude's starting values, tunable*. A skirmish that is a hold
keeps the skirmish bands. A hold has **no "Hardcore faster" check**: it
lasts its turns however it is played (*Claude's reading*, 0851).

**Hardcore is faster than Normal (no par numbers).** Nick doesn't want to set
a turn target per map by hand. The report compares the two bots
automatically: Hardcore's median turns must be **lower than Normal's**,
both over the tries each won with nobody dying (*Claude's reading*, ticket
0506: the engine's check takes one set of tries for both, and "nobody
died and won" is what both success rules share; with Hardcore's whole rule,
≤1 item, Normal, which spends its items, had no tries to compare). This checks that the veteran really plays better; it
is not a per-map par. If Hardcore is not faster, that's flagged as a problem
with the bots, not the map.

*How the check reads on Chapter 2* (ticket 0520): on Kell's Ford it
passes on seeds 1–100 and fails on 101–200, with every band met on both.
Not the village race: Hardcore's slow wins come from waiting. In front of
Hendry's guarded ford it can stand for several turns, ending its turn
with nothing done, because every step forward puts a unit in reach and
ending a turn costs it nothing within the turn it plans (seed 116: no unit
moves on turns 4–10). That is a fault of the bots, tracked by ticket
0523; Chapter 1, where the enemy comes to the army, doesn't show it.
*Fixed* (0523, ADR-0112): the cause was the bots' list of moves to try,
which was full of doomed attacks before the move worth making; with it
fixed, Hardcore is faster on both seed ranges (5 turns against Normal's
6, and 5 against 6.5).

## Surprise reinforcements

**No bot knows about them** (Q8 A). Every bot plays like someone seeing the
map for the first time: while planning, it can't see reinforcements that
haven't arrived yet. An unfair ambush therefore shows up in the numbers.

## How Casual treats its units falling

Decided 2026-10-22 (ticket 0506). With falls costing it nothing at all,
the Casual bot spent its units recklessly, they retreated, and its lord
alone couldn't finish Chapter 1. Nick chose, from three options, **"units
are tools"**:

- A fall doesn't upset Casual: no restart, and in Casual mode the unit
  comes back after the battle. Its success is still only "it wins".
- But it doesn't throw units away either, because it needs them to win:
  a fall costs it a little, like losing a fighter, never as much as a
  win. *Claude's starting values, tunable:* a fall costs a tenth of a
  win, and leaving a unit where it could fall costs a third of that.

This refines Nick's earlier "the # of deaths does not influence bot at
all" (Q4): falls still don't count against Casual's success, and they
matter to how it plays only as fighting strength.

## What a bot knows about the enemy

Like a player: the **danger zone** and the **forecasts**, not the enemy's
mind. Nick (2026-10-21, ticket 0506): "they know the danger zone since the
UI makes it apparent, but they shouldn't know exactly who gets attacked
and if it will crit and what arts are used". So while planning, a bot may
see which enemies can reach which tiles and the numbers a forecast shows,
but it never plays the enemy's turn out with the enemy's real AI, and
never sees the luck to come.

Nick's own yardstick (2026-10-21): as an intermediate Fire Emblem player
he clears Chapter 1 as it is with nobody dying, using the danger zone
overlay and his rewinds. Bots never rewind, so they may land a little
lower, but a bot that does far worse is a weak bot, not a hard map.

## What the report shows

Per bot, per battle:

```
ch01 · Normal tier · 100 tries (seeds 1–100)

Casual   · Casual  · won 64/100                            band 60–85%  ✓
           retreats per try  0: 30  1: 21  2: 25  3+: 24   most: Kael 41×
Normal   · Classic · won, nobody died, ≤3 items: 47/100    band 50–75%  ✗ too hard
           deaths per try    0: 55  1: 30  2: 12  3+: 3    most: Mira 22×
           items per try     median 2  max 7
           turns             median 14
Hardcore · Classic · won, nobody died, ≤1 item: 52/100     band 50–75%  ✓
           turns             median 10 (Normal 14)          faster ✓

try 17 · Normal · lost (lord fell T9) · died: Mira T6, Kael T8 · items 2
…
```

- **Every try** is listed: result, who fell (died or retreated) and on which
  turn, items used, turns (Nick: "statistics on how many units
  died/retreated for each … attempt").
- **Each unit** (ticket 0527, after Nick's Act 1 playtest found Aske
  unable to hurt Chapter 2's armoured guards and Rue doing the killing):
  a line per player unit per battle, with its level arriving, how many
  of the map's enemies it can hurt at all, what it dealt, killed and
  levelled per try, its share of the army's EXP, and a flag when it
  can't hurt enough of them, arrives far below the army or earns too
  little EXP (`docs/playtesting.md`, *Units that fall behind*). It
  **proposes, never tunes**: the player's units, classes and growths are
  Nick's, so a flag is a line to read before he plays, never a failure
  and never a change the autobalance makes. The flagged units are where
  the bots' player-side proposals start (*The player's side: proposed,
  never applied*, ticket 0533).
- **History across runs** ("each epoch", read as each batch of runs): every
  run of the report is kept, so a change shows as "Normal success 47% → 58%
  after the change". *Claude's reading of "epoch"; Nick may correct it.*

## What a miss does

- **Report only** for ✗ and ⚠ (Q9 C).
- **Blocks the change** only when a battle is basically unwinnable: the
  **Casual bot succeeds in under 20% of tries** (*starting value, tunable*).
- Nick expects this never to happen, because battles are **autobalanced**
  (below).

## Autobalancing

Nick doesn't want to tune battles by hand. A dev tool changes a battle until
all three bots land in their bands for its tier. The bots' own settings are
never changed to make a battle pass; only the battle changes.

What it may change (Q11):

| Battle kind | What autobalancing may change |
| ----------- | ----------------------------- |
| **Random skirmish** | Anything: enemy levels, count, classes, gear, positions, reinforcements, and the terrain. |
| **Fixed skirmish, side quest** | Only the enemies' numbers: level, count, gear, and which classes appear. The map, named units (bosses, characters) and objectives stay as authored. |
| **Story battle** | Same as fixed skirmishes. *Claude's reading: Nick grouped fixed skirmishes with side quests; story battles need their script intact, so they get the same limits. Nick may veto autobalancing story battles at all.* |

### The player's side: proposed, never applied

Decided 2026-11-22, ticket 0080. After Chapters 1–4 Nick suggested "more
thorough bots automated balancing (i.e. tweaking not just the enemy but
also the player classes and units and levelups)". Asked whether the bots
should report player-side changes, also apply small ones inside limits,
or neither, he picked **"Report only"**.

- The player's classes, units, growths, level-ups and weapons stay
  Nick's. The autobalancer never changes them; only the battle changes,
  as above.
- The bots **try** player-side changes and **report** which ones put each
  chapter in its band, for example "Aske's Str growth 45 → 55 %: Chapter
  3 Normal 58 → 66 %". Nick picks, and a ticket makes the change (as 0864
  asks him about Tamsin).
- Each report says which unit the change is for and why it was tried: a
  unit the per-unit report flags (it can't hurt the enemies, falls behind
  in level or EXP: ticket 0527) is where the bots look first (*the
  agent's starting rule*).

## Generating a skirmish to order

Nick tells Claude where and what, in words, for example:

> "put a lv 35 skirmish on grid 10,10 of the world map, mix of units"
>
> "a lv 40 skirmish on grid 13,13, only in Chapter 2, all mages"

Claude generates it with a dev tool and adds it to the game data:

- **"Lv 35" means a lv 35 battle** (Nick): the enemies are around lv 35 (the
  node's level marker shows 35, `world-structure.md`), and the bots play it
  with **a lv 35 army**: the units the player would have recruited by that
  point in the story, at lv 35, with ordinary gear for that point.
- Unit mix, place on the grid, and which chapters it appears in are taken
  from the request.
- The tool autobalances it (random-skirmish rules above) until the three bots
  land in the bands for its tier (skirmishes are Easy or Normal,
  `world-structure.md`).

## The grinder bot

Decided 2026-11-30, ticket 0087 (with forging, `weapons-and-items.md`,
*Forging*, and the beasts, `beasts.md`). On balancing crafting (2026-11-16):

> "if we require a minmax build the game becomes grindy which stalls the
> SRPG flow. If we don't require a minmax build then the game gets
> bloated numbers if a player does grind. So we need gated progression"

> "yes we would need a grinder bot"

Asked how much easier a fully forged army may find a story battle, of
at most 10 points more wins, that plus one turn faster, 15 points, or
one turn:

> "with the min bands fixed we can make forging matter more like 20%
> easier / 2 turns faster. But its very dependent on the bot style. Like
> a hardcore bot probably already clears super fast so there's less
> wiggle room vs a casual bot that farms might easily clear 3 turns
> faster bc there's just more wiggle room. maybe another design ticket
> here"

- **Two armies play every story battle:** the **shop-only** army the
  bands are set for (bought gear only, no forging; the bands above are
  always met without crafting), and the **grinder** army, which has
  gathered every material the rules allow by that point and forged
  everything it can.
- **What the grinder has** is an upper bound: every part of every beast
  it could have fought by then broken, every kill's drops, and the trade
  shop bought out with the most generic material the delve floors and
  beast fights could have given (`beasts.md`). Beasts can't be farmed,
  so the bound is finite.
- **The margin** (*tunable*, Nick's starting numbers): for each bot, the
  grinder army's success rate may be at most **20 points** higher than
  the shop-only army's, and it may win at most **2 turns** faster on
  average. Example: Casual wins Chapter 6 in 40% of tries shop-only; the
  grinder may win at most 60%, and if the shop-only Casual bot takes 11
  turns on average, the grinder may not average under 9.
- **The margin for each bot** (Nick: "very dependent on the bot style":
  Hardcore has less room, Casual more) is ticket 1435. Until then the one
  margin above applies to all three.
- **A miss is reported**, like a band missed (✗), and never blocks a
  change (*the agent's starting rule*, as *What a miss does*). It points
  at a forging number to lower (1099's caps, 1434's traits), never at the
  battle: the battle stays balanced for the shop-only army.
- Built by ticket 1276.

## Open sub-questions (deferred)

- The grinder bot's margin for each bot: 1435.
- Per-battle overrides of the bands (Nick: "maybe C later").
- A "first-timer" bot (Q1 B), if ever wanted.
- Whether the bands feel right: compared against Nick's own play in 0508.
