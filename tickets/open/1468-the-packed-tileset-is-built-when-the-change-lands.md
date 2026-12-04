---
id: "1468"
title: The packed tileset is built when the change lands, so two art PRs don't conflict on it
type: infra
milestone: M0 Foundation
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1468 — The packed tileset is built when the change lands, so two art PRs don't conflict on it

## Context

From the retro of PRs #846–#956
([`docs/research/retro-2026-12-04-prs-846-956.md`](../../docs/research/retro-2026-12-04-prs-846-956.md),
CHURN-2, bucket *Code structure and the content pipeline*; its sibling is
the 1451 amendment).

`cargo shuyi tileset-import` writes a packed tileset (a generated sheet
plus its mapping) into the private repository from
`assets-src/tilesets/tiny_tales.ron`. Two art PRs that each import art
both rewrite the same generated sheet, so the second has to merge private
`main`, re-run the import and replace its private PR. That happened to
#879 (0460) after #875 (1378): commit 93d5b33a "Merge main (1378's lamps)
and re-pack the tileset with both", private #45 closed for #46, 21 h open
with 7 merges of `main` (`tickets/done/0460`, lines 180–188). Chapters
2–8's map-touch tickets (1371–1377) will import more art, often in
parallel.

## Nick input

None.

## Scope

**In:**
- Commit only the sources on a branch (the mapping rows and the bought
  pictures), and build the packed sheet where everything meets: in
  `private-land.yml` when the change lands, or at build time from the
  mapping, whichever ADR-0135's land flow allows with less code.
- The build and CI read the same sheet a local `tileset-import` makes
  (a check that the committed or built sheet matches the mapping).
- Amend content-change's art steps to match.

**Out (do not do):**
- Changing the tileset format or the importer's layers (1451).
- The public mapping `.ron`: it is text and merges cleanly.

## Implementation steps

1. Read `tileset_import.rs`'s output step, `private-land.yml` and
   ADR-0135.
2. Pick where the sheet is built and write the choice into ADR-0135 (or a
   short new ADR if it changes the land flow's shape).
3. Move the generation there; keep `tileset-import` working locally for a
   session that wants to see the art.
4. Test with two branches that each add a row.

## Acceptance criteria

- [ ] Two private branches that each add a tileset row merge with no
      conflict, and the landed sheet holds both (shown in the notes).
- [ ] `cargo run -p trpg-app --features private-assets` shows both rows'
      art after the land.
- [ ] content-change describes the new art step.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the sheet built from a mapping matches `tileset-import`'s
  output.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
