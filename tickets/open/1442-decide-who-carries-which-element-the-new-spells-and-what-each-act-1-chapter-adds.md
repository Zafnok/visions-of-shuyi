---
id: "1442"
title: "Decide: who carries which element, the new elements' spells, and the element each Act 1 chapter adds"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1442 — Decide: who carries which element, the new spells, and each chapter's element

## Context

0085 (2026-12-01, `docs/design/magic.md`, *Element states on tiles*)
decided six elements (Fire, Ice, Water, Lightning, Wind, Oil), marks on
units like Genshin's, and that elements come from **both** an innate
element per class or named character (its Combat Arts strike with it)
and from spells. It also decided that the system starts in **Chapter 1**
and grows (Nick):

> "can start at ch1 but slowly ramp up interactions... so ch1 is mostly
> fire + water and maybe oil / ch2 can have one new element and all
> interactions that come with it, / ch3 one more new one, / ch4 is open
> map so it can then have different ones per skirmish and such..."

It left three things open, which this ticket asks:

1. **Who carries which element**: each class's innate element (or
   none), and each named character's where it differs. Act 1's cast is
   in `assets-private/content/data/characters.ron` and
   `assets-private/story/characters/`; today only Rue (Fire, with Cinder
   Oath) and the Mage line (Fire, then Frost) have one.
2. **The new elements' spells** (Water, Lightning, Wind, Oil): names,
   numbers in today's starter-spell format, which classes learn them at
   which level. Oil might be an item instead (a flask) and Water a
   bucket or rain; ask, don't assume.
3. **Which element Chapters 2 and 3 add**, whether Chapter 1 has Oil,
   and how Chapter 4's skirmishes vary them.

**A story question sits inside 1 and 2.** In the story bible, magic is
vows sworn to the memory of dead gods, one god per kind of spell
(`assets-private/story/bible.md`, *Rules of magic*). Where Water,
Lightning, Wind and Oil come from in that world (new gods, the old ones'
vows reaching further, or no vow at all, such as oil in a flask) is
Nick's to decide, and its answer goes in the private repository's
`story/design/` (the `content-change` skill). Nothing here writes
dialogue (writing waits for the writer, 0766).

## Nick input

**Decision** (`ask-nick`, with the question pop-up): options from real
games plus "describe your own", each shown as a player situation with
numbers. Check every game claim before showing it. Show the cast as a
table (who, class, chapter they join, element proposed), and the
chapter ramp as a table (chapter, elements in play, the battle's
terrain that uses them). Several rounds are likely.

## Scope

**In:**
- The three questions above, recorded in `docs/design/magic.md` under
  *Element states on tiles* (a new part, *Who carries which element*),
  Nick's words verbatim, numbers marked *tunable*; the story part in the
  private `story/design/` with its pin file (`content-change`).
- The `docs/design/README.md` row.
- Updating 1441's and 1444's text if an answer changes them.

**Out (do not do):**
- Building anything (1441, 1444).
- The look of an element (1440).
- Writing lines, tips or battle notes (0766).

## Implementation steps

1. Read `magic.md` (*Element states on tiles*, *Starter spells*,
   *Personal signature spells*), `progression.md` (the class tree), the
   bible's *Rules of magic* and the Act 1 cast's sheets, and the battles
   of Chapters 1–4 (`assets-private/content/battles/`), for what terrain
   each already has (rivers, forests, a burned village).
2. Ask in rounds with `ask-nick`.
3. Write the part, the README row, the story part and the follow-up
   changes, and move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] `docs/design/magic.md` has *Who carries which element* with Nick's
      words verbatim and a table of classes, characters, spells and
      chapters.
- [ ] The story part is in the private repository, its pin file in this
      PR (`cargo xtask assets-pin --add`).
- [ ] 1441's and 1444's text match the answers.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
