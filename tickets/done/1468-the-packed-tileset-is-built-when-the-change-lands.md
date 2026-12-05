---
id: "1468"
title: The packed tileset is built when the change lands, so two art PRs don't conflict on it
type: infra
milestone: M0 Foundation
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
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

- [x] Two private branches that each add a tileset row merge with no
      conflict, and the landed sheet holds both (shown in the notes).
- [x] `cargo run -p trpg-app --features private-assets` shows both rows'
      art after the land.
- [x] content-change describes the new art step.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the sheet built from a mapping matches `tileset-import`'s
  output.

## Completion notes

**Where the sheet is built: by the land** (ADR-0141, amending ADR-0135
§4 and ADR-0052). No pull request's CI reads the bought art (ADR-0040
§5), so building it at build time would have put `library/` and the
importer into every build that shows the art (the release, the web,
local runs) for nothing; the land is one place, run only when art lands.

- **A branch commits the sources only**: the mapping rows in the game,
  the bought pictures in `library/` on the private branch. `cargo xtask
  assets-pin --add` refuses a private branch whose commits change
  `game/tilesets/tiny_tales.png` or `.ron` (against the private
  `origin/main`) and names the fix; it ignores the two files when they
  are only packed locally, uncommitted. `resolve.sh` (CI's pin merge and
  `--resolve`) puts a locally packed sheet back before switching.
- **`private-land.yml` packs it**: after landing the pull requests and
  before the fold, it checks out the private `main` (`game`, `library`,
  `content`, shallow) under the game's `main`, runs `cargo xtask
  tileset-import --check`, and when stale packs, commits `Pack the
  tileset for the game's <sha>` to the private `main` and pushes; the
  fold then moves `assets-private.rev` there (`[pin] Pack the tileset`
  when no pin file landed). It also runs when a push changes the mapping
  or the importer's files without a pin file. The token reaches only the
  fetch and the push (`git -c`), never the build. A failed pack goes in
  the `private-land` issue.
- **`tileset-import --check`** (new): packs in memory and names each
  file that isn't what the mapping packs. `run` is now `pack` + write.
- content-change §*Art for the tileset*, `assets/tilesets/README.md` and
  the importer's usage describe the new step.

**The two branches** (acceptance 1), run locally against the real
private repository, nothing pushed (scratch branches `t9001-demo-a`,
`t9002-demo-b`): each private branch added one picture under
`library/demo/` and touched no sheet; each game branch added one prop
row (`demo_a`, `demo_b`) to the `rogue_adventure` look.

- `resolve.sh <base> <a> <b>`: "took … as it is", "merged …", no
  conflict; both pictures in the result.
- `git merge-file` of the two mappings: clean.
- `tileset-import --check` then named both files stale; `tileset-import`
  packed them (256×1184, 33 moving tiles); `--check` then passed, and
  the tileset file holds `"demo_a": (at: (13, 23), …)` and `"demo_b":
  (at: (14, 23), …)`.
- In the game (acceptance 2): with that packed sheet, and Chapter 1's
  four lamps swapped for `demo_a` and `demo_b` in the checkout (not
  committed), `cargo run -p trpg-tools --features private-assets --
  shuyi frame-png … --battle ch01` (the game's private-assets build in
  the Harness) drew both at the road bridge: the lamp picture of
  `demo/a.png` on its left, the two-tile Atlantis picture of
  `demo/b.png` on its right. The picture shows a real map, so it isn't
  committed (ADR-0118). The checkout, the map and the mapping were then
  put back and the scratch branches deleted.
- For contrast, the old way: branches that each committed their own
  packed sheet failed `resolve.sh` with a conflict (what #879 met), and
  `assets-pin --add` on one now says "the private branch … commits the
  packed tileset (game/tilesets/tiny_tales.png,
  game/tilesets/tiny_tales.ron) …".
- Before the demo, `tileset-import --check` passed on the base pin
  `87785a2`: the landed sheet is what the mapping packs today.

**Deviation:** the ticket says `cargo shuyi tileset-import`; the
importer runs as `cargo xtask tileset-import` (ADR-0129: xtask runs the
tool program's commands by their old names), which every text here uses.

Nothing for the playtest: no gameplay change, only how the tileset is
built.
