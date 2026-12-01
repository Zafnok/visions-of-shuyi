---
id: "1441"
title: "Innate elements on classes and characters, arts that strike with them, and the new elements' spells"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1091", "1442"]
nick_input: answer-first
completed:
---

# 1441 — Innate elements, arts that strike with them, and the new spells

## Context

0085 (2026-12-01, `docs/design/magic.md`, *Element states on tiles* →
*The elements*) decided that elements come from **both** an innate
element on each class or named character and from spells (Nick:
"Both"). A unit's Combat Arts strike with its innate element; its plain
attacks stay neutral. A named character's own element wins over its
class's (the agent's starting rule). 1091 adds the elements Water,
Lightning, Wind and Oil to the rules; 1442 decides who carries which and
which spells exist. This ticket builds the data fields, the arts'
element and the spells Nick picks.

Today: `ClassDef` (`crates/core/src/class.rs` and
`assets-private/content/data/classes.ron`) has `affinities` but no
element; characters (`characters.ron`) have none; arts
(`assets-private/content/data/arts.ron`, `crates/core/src/art.rs`) have
no element; a strike's element comes from the spell or the weapon
(`WeaponStats::element`, `crates/core/src/combat.rs`).

## Nick input

**Answer first:** ticket 1442 (who carries which element, the new
spells). Nothing after merge: verified by tests and the bots.

## Scope

**In:**
- `element: Option<Element>` on `ClassDef` and on named characters, read
  as the character's, else the class's.
- Combat Arts strike with the unit's innate element (so they mark and
  react through 1091 and 1439); plain attacks stay neutral.
- The new spells 1442 decides, in `spells.ron` and the class lists.
- The unit info screen's line of a unit's element
  (`crates/ui/src/screens/battle/info.rs`), words in `assets/lang/`.
- The data from 1442 for the classes and characters it names.

**Out (do not do):**
- Putting elements into Act 1's battles and rebalancing them (1444).
- Forged weapons' elements (0087, 1099).
- The picture of an element on the info screen beyond its word (1440
  picks the marks' pictures; reuse them if 1440 is done).

## Implementation steps

Expected size (ADR-0092): about **200 production lines** plus data.
Comparable: `affinities` on classes (0304, 0410). PR about 900.

1. Read `magic.md` (*Element states on tiles*) and 1442's answer.
2. The fields and their loaders; the content check refuses an unknown
   element.
3. `Unit::combat_input` (`crates/core/src/item.rs`): an art's strikes
   take the innate element; a plain attack keeps the weapon's.
4. The spells and the class and character data from 1442.
5. The info line; snapshot it.
6. `cargo xtask playtest` on Act 1. Arts now mark and react, so bands
   may move; report them in the PR. 1444 rebalances.

## Acceptance criteria

- [ ] `an_art_strikes_with_the_units_innate_element`,
      `a_plain_attack_stays_neutral`,
      `a_characters_element_wins_over_its_class`.
- [ ] The content check refuses an unknown element on a class.
- [ ] A snapshot of the info screen with a unit's element.
- [ ] The bots' Act 1 bands in the PR, with any that moved.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the element a strike takes.
- Snapshot: the info screen.
- Bots: Act 1's bands reported.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
