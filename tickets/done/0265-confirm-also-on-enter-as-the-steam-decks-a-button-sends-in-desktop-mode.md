---
id: "0265"
title: "Confirm also on Enter, which the Steam Deck's A button sends in Desktop Mode"
type: bug
milestone: M1 Engine
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-03
---

# 0265 — Confirm also on Enter, which the Steam Deck's A button sends in Desktop Mode

## Context

Nick, 2026-11-29, playing the Linux package on a Steam Deck (engine ticket
3032's listening copy: this game's `main` at 2a4ab1af on the scratch branch
`scratch/engine-3032-listen`): "in desktop mode, the controls work except
for A button, I need to bring up the on screen keyboard to press F instead
which is awful. It's weird bc dpad and the B button work".

Why: started from Desktop Mode, the game gets no pad. Steam's default
Desktop layout turns the Deck's controls into keys: **Enter** for A,
**Escape** for B, the **arrow keys** for the D-pad, **Space** for Y and the
on-screen keyboard for X (Steam community, *default desktop config*, late
2022; Arch wiki, *Steam Deck*; check the Deck's own *Desktop Layout* screen,
Steam → Settings → Controller). In `assets/data/keymap.ron` the arrows move
the cursor and Escape is the fixed cancel, so the D-pad and B work; but
Confirm is `["f"]` in `RightHanded` and `["j"]` in `LeftHanded`, and Enter
is bound in neither layout (only in `layout_picker`), so A does nothing.

Enter is free in both layouts (2026-11-29, `grep -n Enter
assets/data/keymap.ron`: only `layout_picker`'s Confirm). The engine's own
template and Hello, Grid bind Confirm to `["Enter", "Space", "z"]`. In Game
Mode the Deck is a pad through Steam Input and `pad`'s `South` confirms, so
nothing changes there. Engine ticket 3012 (the Steam Deck target) is told of
this finding.

## Nick input

None. Verified by the keymap's tests and a test that Enter confirms in each
layout; what is left to feel by playing goes on the Act 1 playtest's
checklist (1064).

## Scope

**In:**
- `assets/data/keymap.ron`: Confirm gets `"Enter"` as its **second** chord
  in both layouts (`["f", "Enter"]`, `["j", "Enter"]`), so the help text,
  which shows the first chord, still says F or J.
- `docs/design/controls.md`: the two layouts' default keys say Enter
  confirms too, and why (the Deck's Desktop layout, and any keyboard
  player's habit).
- A test that, in each layout, pressing Enter on a screen that takes
  Confirm acts as Confirm (the keymap's own tests, beside those of the
  layouts' defaults).

**Out (do not do):**
- Binding Space or any other key Steam's layout sends (Space is End turn
  already; X opens Steam's keyboard).
- Reading the Deck as a pad in Desktop Mode (Steam keeps it), or anything
  of engine ticket 3012's.
- The Key bindings screen: Enter is an ordinary chord there, rebindable
  and clearable like the others.

## Implementation steps

1. Add `"Enter"` to Confirm in both layouts of `assets/data/keymap.ron`,
   after the letter, and update the file's comments if they list the
   defaults.
2. Update `docs/design/controls.md`'s default keys.
3. Add the test; run the keymap's existing tests (a chord on one action
   per key group, at most 3 chords) and fix any snapshot of the Key
   bindings screen that lists Confirm's slots.

## Acceptance criteria

- [x] In both layouts, Enter is Confirm's second chord, and help text still
      names F (right-handed) and J (left-handed).
- [x] A test presses Enter in each layout and sees Confirm.
- [x] `docs/design/controls.md` lists Enter for Confirm, with the reason.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the keymap loads with the new chord; Enter maps to Confirm in each
  layout.
- Snapshot: the Key bindings screen's Confirm row, if a snapshot shows it.

## Completion notes

- `assets/data/keymap.ron`: Confirm is `["f", "Enter"]` (right-handed) and
  `["j", "Enter"]` (left-handed); help text still names F or J.
- `docs/design/controls.md`: the Bindings table lists `Enter` for Confirm,
  with a note on why (the Deck's Desktop layout, a keyboard player's habit).
- Tests: the keymap's layout tests check Enter is Confirm and Confirm's
  chords are the letter then Enter (18 chords per layout now); a played
  test, `enter_confirms_in_each_layout`, presses Enter on the title in each
  layout and opens the game.
- Deviations: four UI tests used Enter as a spare key for Confirm end turn
  (`split_keys`, `controller`, `key_bindings_screen`); they use `Insert`
  now. The saved-keys repair test's "clash" case gave Info only `f`, which
  now leaves Confirm with Enter and is kept, as the engine's repair says;
  it gives Info `f` and `Enter` so Confirm is still left with none.
- Snapshots: the Key bindings screen shows Enter in Confirm's second slot,
  and the layout picker's preview (its snapshot and legend unit test)
  lists `f/Enter` and `j/Enter` for select.

### For the Act 1 playtest (1064)

- On the Steam Deck in Desktop Mode, A (Enter) confirms. Nothing else to
  judge: the letter keys and the pad are unchanged.
