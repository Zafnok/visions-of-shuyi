---
id: "0085"
title: "Decide: element states on tiles and how spells react with them"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: decision
completed: 2026-12-01
---

# 0085 — Decide: element states on tiles and how spells react with them

## Context

On 2026-11-16 Nick ran five rounds of research on the game's storefront
hook. Several directions came out of it. Nick agreed to this one as a
foundation the rest stands on: element states on tiles, with spells
reacting to a tile's current state. The chain it starts is 0085–0088,
0772, 1091–1099 and 1275–1281. This ticket decides the element rules.
1091 builds them.

Nick's words:

> "I rather have innate elements, or interaction between casted spells
> and the terrain's current affected element"

> "elemental combos [like Genshin], or chain combos from DmC [Devil May
> Cry], stuff like that... idk how it can work in an SRPG tho"

> On Triangle Strategy's terrain reactions (fire melts ice into puddles,
> ice puts out fire, lightning spreads on water): "yea we should have
> this I guess"

> On powder kegs whose fuse counts the enemy's actions: "its ok but we
> shouldnt have on every map just some"

**What is decided today** (`docs/design/magic.md`):
- *Elements and affinities:* Fire, Ice and None. There's no triangle.
  Lightning was left out because it wouldn't read in ASCII. The picture
  look is now the main look, so that reason is weaker.
- *Terrain magic:* Fire on `forest` makes `burning` for one round, then
  `burnt`. Ice on `water` or `sea` makes `ice` for good. Casting at a
  unit never changes terrain. "Other interactions… **don't exist yet**.
  Adding one is a design change."
- *Push:* a unit pushed into `burning` takes 5 collision damage.

Elemental classes exist (Fire Elemental, Frost Elemental), with Weak,
Resist and Absorb.

Dialogue writing is paused (0766). Battle notes are chapter data, and new
ones wait for the writer. Nothing here needs new dialogue.

Unparked on 2026-11-30: Nick took the systems work off the writer
audition (0766), which has fallen behind the game. Only writing waits
for the writer now: any battle note, tip or dialogue line this needs
still waits for 0766 (`AGENTS.md` rule 3).

## Nick input

**Decision** (`ask-nick`): at most three questions per message, each
option shown as a player situation with numbers, and with options from
real games plus "describe your own". Check every game claim before
showing it. Several rounds are likely. The answers go into
`docs/design/magic.md` under a new section, *Element states on tiles*.

**1. What can a tile hold?**
- A. **Three states:** wet, burning, frozen. Rivers and sea always count
  as wet. This is a small, readable set, like Octopath's weaknesses.
- B. **Five:** add smoke (blocks ranged attacks) and mud (costs 1 more to
  move). This is closer to Divinity: Original Sin 2's surfaces.
- C. Describe your own.

**2. Which reactions are there?** Each option is shown with a Chapter 6
example, and the rows say what changes from today.
- Fire on frozen: melts it back to water. A rider standing on it is
  pushed off by the push rule (5 damage).
- Ice on wet: freezes the tile, and the unit on it is rooted (it can't
  move next phase).
- Fire on wet: makes steam, which blocks attacks from range for one round.
- Ice on burning: puts the fire out a round early.

Options:
- A. Exactly these four.
- B. These four plus lightning on wet, which spreads to every connected
  wet tile, as in Triangle Strategy. This would undo the old "no
  lightning" call.
- C. Describe your own.

**3. Does casting at a unit react with the tile under it?** Today only a
cast on an empty tile changes terrain.
- A. Yes. An elemental hit reacts with the tile under the target, like
  Genshin's "the second element triggers the first".
- B. Only combat arts with an element do, and spells stay as today.
- C. Describe your own.

**4. Do units carry an innate element?**
- A. Yes, one per class or character. Its *arts* strike with that
  element, and plain attacks stay neutral so the map doesn't churn every
  turn.
- B. No. Only spells and forged weapons (0087) carry elements.
- C. Describe your own.

**5. Does the forecast show the reaction before you commit?**
- A. Yes, always ("Melts ice · rider pushed · 5 dmg"), like Into the
  Breach. Only hit and crit stay as odds.
- B. Only once the player has seen that reaction once.

**6. Powder kegs on some maps** (Nick: "just some"):
- A. Yes. A keg's blast is a cross that stops at walls, breaks fences,
  burns forest, cracks ice, and sets off other kegs, Bomberman-style.
  Its fuse counts enemy actions, so it goes off during their turn. A
  unit next to a keg can kick it, and on ice it slides the whole lane.
  2–4 kegs on a map at most.
- B. Not now. Park it as a later map feature.
- C. Describe your own.

Also ask whether the Act 1 maps that are already built keep today's
rules, with the new reactions starting from a named chapter.

**7. Light in dark dungeons** (added by 0088, 2026-11-30: Nick, "forget
elemental interactions, and note that 0085 should handle them"). Delve
floors are dark and each unit sees 2 tiles (`docs/design/delves.md`, *The
dark*). Ask whether and how the elements change light there: does fire
light tiles (and for how long), do ice or water put a light out, does
frozen ground glow, and are there light sources such as braziers that a
fire spell lights. Show it on a dark floor in the picture look, as 0088's
pictures did.

## Scope

**In:**
- Running the questions with Nick and recording his answers, with every
  number marked *tunable*, in `docs/design/magic.md`, *Element states on
  tiles*.
- Updating 1091's text if an answer changes what it builds (for example,
  kegs become a ticket of their own).
- The `docs/design/README.md` row.

**Out (do not do):**
- Building anything (1091).
- Forged weapons' element traits (0087).

## Implementation steps

1. Read `docs/design/magic.md` (*Elements and affinities*, *Terrain
   magic*), `terrain.md` and `turn-structure.md` (phases) so every option
   is shown with real numbers.
2. Run the questions with `ask-nick`, using mockups in the picture look.
   Nick, 2026-11-16: "the game has mostly moved past glyphs beyond
   legacy compat".
3. Write the section, the README row and the follow-up changes, and move
   this ticket to `done/` in the same PR.

## Acceptance criteria

- [x] `docs/design/magic.md` has *Element states on tiles* with Nick's
      words verbatim and the derived rules.
- [x] 1091's text matches the answers.
- [x] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision).

## Completion notes

Decided with Nick over three rounds of the question pop-up (2026-11-30
to 2026-12-01). The first round came with a picture-look mockup of the
four reactions this ticket sketched (staged with `frame-png` on a
throwaway battle, kept local because it shows the bought art). Recorded
in `docs/design/magic.md`, *Element states on tiles*, with Nick's words
verbatim; the older lines it replaces are marked there.

**What Nick decided:**
- More ambitious than this ticket's options ("like BG3 / DOS 2 / genshin
  reactions that have many more interactions"): **six elements** (Fire,
  Ice, Water, Lightning, Wind, Oil; Lightning comes back), **six tile
  states** (wet, burning, frozen, steam, charged, oily) and a table of
  about twenty tile reactions.
- An elemental hit on a unit reacts with the tile under it, **forests
  too**.
- A hit **marks the unit with its element** and a second element reacts,
  **like Genshin** (nine pairs).
- Elements come from **both** an innate element on arts and spells.
- The table is **a starting set**, to trim or add in playtest or when an
  effect is too hard to draw.
- The **forecast always shows** the reaction.
- **Powder kegs**, on some maps, in a ticket of their own.
- **Light on dark delve floors** (question 7, which 0088 added while
  this ticket was open, asked after merging `main` with a dark-floor
  mockup): "Fire lights, water puts out". A burning tile lights 2 tiles,
  a charged one 1, and a lit brazier 3 for the visit.
- **From Chapter 1, ramping up:** mostly Fire and Water (maybe Oil) in
  Chapter 1, one new element in Chapter 2, one more in Chapter 3,
  different ones per skirmish on Chapter 4's open map; "lets not get too
  attached to current act 1 'fully balanced'".

**Deviations from the ticket:**
- Q1 and Q2 were answered "more ambitious" and "more", so a second round
  asked which elements, whether units carry marks and where elements
  come from, and showed the full reaction table to accept.
- Option B of Q1 named Divinity: Original Sin 2 for mud. I couldn't
  confirm DOS2 has mud, so the question named Baldur's Gate 3's mud
  instead. Every other game claim was checked before asking.
- The ticket's Q3 option B ("only arts with an element") was replaced:
  no art had an element yet. Q4–Q6 were asked in the second and third
  rounds in the new form.
- 1091 no longer fits one PR (ADR-0101), so it was split. It keeps the
  tile layer.

**Follow-up tickets:** 1439 (marks on units and the pair reactions),
1440 (the states and marks on screen and the forecast's line, pictures
picked with Nick), 1441 (innate elements, arts that strike with them,
the new spells), **1442** (Nick decides who carries which element, the
new spells, and which element Chapters 2 and 3 add; a story question
too, since magic is vows to dead gods), 1443 (powder kegs), 1444 (Act 1's
battles bring the elements in; blocks 1064, since the elements now start
in Chapter 1), 1445 (light from the elements on dark delve floors,
after 1278). 0852–0854 (Chapters 6–8's battles) take the elements in
either order. ROADMAP: Lane M and the hook's row 1.

### For the Act 1 playtest (1064)

The agent's starting rules in *Element states on tiles*, for Nick to veto:
- A new state replaces the old one on a tile, unless a reaction says
  otherwise.
- "Open ground" is any tile a ground unit can stand on that isn't water
  or sea.
- A state's rounds count down at the start of its maker's phase.
- A hit reacts once per combat, counters included.
- A tile cast may aim at an occupied tile, doing no damage there.
- Wind pushes away from the attacker.
- A unit on a wet tile counts as marked with Water.
- An absorbed hit leaves no mark.
- Water + Oil only washes the mark off.
- An Oil mark gives Mov −1.
- Ice + Oil and Lightning + Oil don't react.
- Multipliers apply before crit.
- A unit reaction comes before a tile reaction.
- A named character's element wins over its class's.
- A keg's fuse is lit when the keg is first hit, kicked or caught in
  fire or a blast, and fire on a keg sets it off at once.
- The keg's numbers (2 tiles each way, 10 damage, 3 actions) are
  starting values.
- Two to watch in the delves (1445): the light numbers (2, 1 and 3
  tiles), and that a fire the party sets also shows the party to the
  enemy.
