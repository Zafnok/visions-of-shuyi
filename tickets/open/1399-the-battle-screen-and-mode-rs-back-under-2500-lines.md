---
id: "1399"
title: The battle screen and mode.rs back under 2,500 lines, kept there by a pr-size warning
type: infra
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1399 — The battle screen and mode.rs back under 2,500 lines, kept there by a pr-size warning

## Context

From the retro of PRs #736–#844
([`docs/research/retro-2026-11-28-prs-736-844.md`](../../docs/research/retro-2026-11-28-prs-736-844.md),
T10, bucket *Code structure*). It is the 04xx block's work, filed in 13xx
because 04xx is full.

`crates/ui/src/screens/battle/mod.rs` was edited by 24 of 64 code PRs in
the window (the next files had 9 each). It was 3,595 lines at #735, 3,886
just before #790, 2,996 after #790 (ticket 1291) and is 3,110 today (172
fns). 1291's acceptance became "700 shorter", not the 2,500 cap the last
sweep expected (`friction-2026-11-17.md:106`), so nothing stops the
regrowth. `battle/mode.rs` went 2,748 → 2,967 lines (143 fns), edited by
#738, #777, #784, #800 and #831. Misses in `mod.rs` cost 6 PRs extra
Mutants rounds of 17–30 minutes (about 2.5 hours, an estimate).

## Nick input

None.

## Scope

**In:**
- `cargo xtask pr-size` warns (never fails, ADR-0101) when a PR adds net
  lines to a `.rs` file over 2,500 production lines.
- Move `with_info_hint`, `settle_lessons`/`tick_lessons` and
  `begin_frame`'s guards out of `BattleScreen` into the Guide (1291's
  module) or into view builders, with unit tests there.
- Split `mode.rs` by mode family into submodules.
- Both files end under 2,500 production lines.

**Out (do not do):**
- `core/battle.rs` (4,083) and `tileset_import.rs` (1405/1406): the
  warning will name them; splitting them is other tickets.
- Any change of behavior or look: snapshots stay as they are.

## Implementation steps

1. Add the warning to `pr-size` in `crates/xtask`.
2. Move the functions above; keep each move a separate commit.
3. Split `mode.rs`; run `cargo xtask code-lines` before and after.

Expected size: about 1,200 lines moved, 150 new (the warning and tests).

## Acceptance criteria

- [ ] `wc -l` (production lines per `code-lines`) of both files is under
      2,500.
- [ ] `pr-size` warns on a stand-in PR that grows a 2,600-line file.
- [ ] No `.snap` file changes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the moved logic in its new module; the `pr-size` warning.

## Completion notes

*(Filled in by the session that completes the ticket.)*
