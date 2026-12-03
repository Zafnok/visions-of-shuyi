---
id: "1455"
title: The action menu and an unbound key get a rider off and back on her horse
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["0334"]
blocks: ["1064"]
nick_input: none
completed:
---

# 1455 — The action menu and an unbound key get a rider off and back on her horse

## Context

Split from 0334 before coding (ADR-0101): the whole of 0334 measured
about 2,200 changed lines, past the 2,000 its own *Expected size* set
as the split line, because the new `Command::Act` field touches about
220 places that build or match an `Act`. As 0334 said, 0334 keeps the
core and this ticket takes the battle screen.

0334 built the rule (0083's decision, `docs/design/terrain.md`,
*Getting off and back on a horse*) in `crates/core`:

- `Unit.mount`, a `Mount { on_foot, locked }` (saved with the battle);
- `Command::SetMount { unit, on_foot }` (the change **before moving**,
  free, refused with a `CommandError` when not allowed) and its
  `Event::MountChanged { unit, on_foot }`;
- `Command::Act`'s field `mount: Option<bool>` (the change **after
  moving**: `Some(on_foot)`, applied after the move and before the
  action; `None` for every other act);
- `ActionKind::Dismount` / `ActionKind::Mount` in
  `BattleState::actions_at(unit, dest)`: offered exactly when the change
  is accepted there (the unit's own tile means before moving, any other
  tile after moving);
- `BattleState::with_mount(unit, on_foot)`: a copy of the state with
  the unit changed, for the screen's forecasts after an after-move
  change.

Until this ticket, nothing in the game offers the change:
`TILE_ENTRIES` (`crates/ui/src/screens/battle/mode.rs`) has no row for
the two kinds, so `menu_entries` leaves them out, and no key sends it.
The persona bots don't change either (0334).

## Nick input

None (0083 answered it). Verified by tests through the battle screen,
`cargo shuyi frame-png` pictures of the menu in the PR, and the map
scene's tests; what is left to judge by playing goes on the Act 1
playtest's checklist (1064).

## Scope

**In:**

- **The action menu line.** `MenuEntry::Dismount` and `MenuEntry::Mount`
  rows in `TILE_ENTRIES`, their text `battle.menu.dismount` /
  `battle.menu.mount` in `assets/lang/en/ui.ron` (and the `test` pack's
  rule for new keys, `cargo shuyi lang-status`), and their help lines
  (`battle.help.*`, `crates/ui/src/screens/battle/mod.rs` ~:2089). The
  menu shows them only because `actions_at` offers them: no rule of its
  own in the UI.
  - **Before moving** (the menu opened on the unit's own tile): choosing
    it sends `Command::SetMount` and goes back to choosing a
    destination, with the move range drawn again for the new state.
    Check how `mode.rs` opens the menu on the unit's own tile.
  - **After moving**: choosing it keeps the menu open and remembers the
    change on the selection (`Selection`, e.g. `mount: Option<bool>`);
    every `Command::Act` the screen then sends for that unit carries it
    (attack, arts, magic, items, skills, shop, open, evacuate, seize,
    escape, wait: the builders listed by `grep -rn "Command::Act {"
    crates/ui/src`), and the forecasts and lists read the state with the
    change (0334's copy of the state). The line is not offered again
    once chosen (it is once a turn); cancelling the menu drops it.
- **A new input action**, e.g. `Action::ToggleMount`, with **no default
  key** on any layout, pad or Playdate (Nick: "optional, not bound by
  default key"), listed on the key-binding screen so a player can bind
  it. Pressed with a unit selected, it does what the menu line does at
  that moment (nothing when the line isn't offered). Follow the
  `keyboard-input` skill: an unbound action must pass `check-keys`; if
  the keymap can't say "no default", make the smallest change, game-side
  or engine-side (`engine-change`, with Nick's OK).
- **The map scene** (ADR-0038): `UnitView`
  (`crates/ui/src/map_view/scene.rs` ~:89) gets `on_foot: bool`, from
  the unit (or the selection's remembered change while the menu is
  open). The skins paint nothing new (0089 decides the glyph mark and
  the combat picture), except one thing 0499 left: **the sprite skin
  picks the picture on foot**. `paint_pictures`
  (`crates/ui/src/map_view/sprite/units.rs` ~:350) uses
  `Tileset::on_foot_picture(&ClassId)` (`crates/content/src/tileset.rs`)
  in place of `unit_picture` for a unit whose `on_foot` is true, a named
  character's own picture first, as `unit_picture` does.
- **The side panel** shows the unit's Mov and Spd on foot (it reads the
  unit through 0334's one place; a test says so).
- **The forecast's `!`** (effective) is not shown for a rider on foot (a
  test says so).

**Out (do not do):**
- Anything in `crates/core` beyond a small helper the screen needs
  (0334 did the rules).
- The persona bots choosing to get off (a later ticket if the balance
  bots need it).
- How a rider on foot looks in the glyph look and in combat (0089).

## Implementation steps

1. Read 0334's completion notes, `terrain.md` (*Getting off and back on
   a horse*), `mode.rs` (`menu_entries`, `TILE_ENTRIES`, how the menu
   opens on the unit's own tile, `Selection`), `mod.rs` (help lines),
   and the `keyboard-input` skill.
2. The menu rows, both moments, the remembered change on every `Act`
   builder and in the forecasts.
3. The action with no default key, on the key-binding screen.
4. `UnitView.on_foot`, the sprite skin's picture on foot.
5. Tests, snapshots and `cargo shuyi frame-png` pictures of the menu.
6. Docs: `docs/playtesting.md` if the bots' note changes; the battle
   screen's own docs.

**Expected size:** about 250 production lines (the menu rows and two
moments ~120, the remembered change on the builders ~40, the action ~30,
the scene field and the picture ~40, text ~20) and about 400 lines of
tests; judged by 0409's tile actions (Shop, Open, Evacuate) in the
menu. With docs and this file, about 1,000 changed lines.

## Acceptance criteria

- [ ] The action menu shows Dismount (Mount on foot) for a ready
      mounted unit, before and after moving, and not for a foot unit, an
      enemy, or once the unit changed this turn (tests through the
      battle screen).
- [ ] Before moving, choosing it sends `SetMount` and the move range is
      a foot unit's (Tamsin: Mov 5) (test).
- [ ] After moving, choosing it then attacking sends one `Act` with
      `mount: Some(true)`, and the forecast shows her on-foot Spd and
      no `!` from a spear (tests).
- [ ] The new action has no default key, is on the key-binding screen,
      and `check-keys` passes; bound, it does what the menu line does
      (test).
- [ ] The map scene's unit says it is on foot, and the sprite skin
      paints the tileset's on-foot picture for it (tests reading the
      scene and the tileset).
- [ ] The side panel shows Mov and Spd on foot (test).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the menu rows by `actions_at`; the remembered change on every
  `Act` the screen sends; the sprite skin's picture choice.
- Snapshot / integration: the action menu with the line, before and
  after moving; the scene with a rider on foot; `frame-png` pictures.

## Completion notes

*(Filled in by the session that completes the ticket.)*
