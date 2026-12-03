---
id: "1453"
title: "The picture look's menu cursor on the engine's own screens"
type: feature
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1453 — The picture look's menu cursor on the engine's own screens

## Context

1382 put the picture look's menu cursor (Pixel Quest's dark red bar
behind the focused row, its text white, andreyin's hand pointing at it;
`docs/design/look-and-feel.md`, *Windows (the picture look)*, question
3) on every list the game's skins paint: the menus the game paints
through the engine's menu widget (`frames::paint_menu_in`), the shop,
the guides, the rewind list, Preparations' lists and the save slots
(`frames::cursor::focus_row`).

The screens and widgets the **engine** paints itself still draw the
glyph look's focus bar of cells, in the picture look too: Options, key
bindings, the layout picker, the profile screen, the questions' answers
(`widgets/ask`), the name boxes (`widgets/name_entry`) and any menu the
engine paints through `menu::glyph::paint` rather than the game's
`paint_with` (engine `crates/ui/src/screens/*/glyph.rs`,
`widgets/*/glyph.rs`, at pin `81ff016`). The game can't reach their rows:
1380/1381 framed their boxes through the engine's `GameData::panel_look`
hook (engine 3280), which has no part for a focused row.

## Nick input

None (1379 decided the cursor everywhere a menu draws a focused row).

## Scope

**In:**
- An engine hook for a focused row (an engine ticket by the
  `engine-change` skill, with Nick's OK before the engine PR): the
  engine's screens and widgets ask the game for the focused row's look,
  as `panel_look` does for a box, and the game answers with 1382's bar,
  hand and text colour (`frames::cursor`).
- The game's answer, the pin move, and a picture-look test per screen
  reading the bar's and the hand's sprite items.

**Out (do not do):**
- The game's own lists (1382 did them).
- The hand at half a console pixel at window scales other than 2 (1454).

## Implementation steps

1. Estimate the lines (ADR-0092); write the engine ticket and get Nick's
   OK for the engine PR.
2. The engine change, then the pin move and the game's answer.
3. `frame-png` Options, key bindings and a question in both looks.

## Acceptance criteria

- [ ] In the picture look, the focused row of Options, key bindings, the
      layout picker, the profile screen, a question and a name box shows
      the bar and the hand (a test reads their sprite items).
- [ ] Glyph-look snapshots unchanged.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot / integration: a picture-look test per engine screen above.

## Completion notes

*(Filled in by the session that completes the ticket.)*
