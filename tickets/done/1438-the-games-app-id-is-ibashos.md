---
id: "1438"
title: The game's app id is Ibasho's
type: infra
milestone: "Engine: carve"
model: haiku-4.5 / gpt-6-luna
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-01
---

# 1438 — The game's app id is Ibasho's

## Context

The game's reverse-DNS id was `com.zafnok.visionsofshuyi`, after Nick's
GitHub login. The repositories moved to Ibasho Corp.'s organization
`ibasho-corp` (ticket 1437), and Ibasho owns `ibasho.com`, so Nick asked
(2026-12-01) for the id to become `com.ibasho.visionsofshuyi` before
anything native ships.

## Nick input

None.

## Scope

**In:**
- `shuyi.ron`'s `app.id` and the generated `crates/app/src/app_info.rs`.
- The Playdate's bundle id (`crates/tools/src/playdate.rs` and its test,
  `crates/playdate/README.md`).
- `scripts/check-release-package.sh`'s expected Linux `.desktop` name.

**Out (do not do):**
- `app.storage` (`tactical-rpg`): desktop saves (`%APPDATA%/tactical-rpg`)
  and the web build's `localStorage` keys are named by it, not by the id,
  so they keep loading. Never change it.

## What else moves with the id

- A baked pack's stamp is the id and version, so a pack from before this
  change is refused; every build bakes its own, so none is affected.
- The Playdate keeps its data in `Data/<bundle id>/`, so a Simulator or
  device test install starts with no saves (nothing has shipped there).
- The macOS bundle id and the Linux `.desktop` file's name change with
  it; nothing native has shipped.

## Acceptance criteria

- [x] No file outside history names `com.zafnok.visionsofshuyi`.
- [x] `app.storage` is unchanged.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the Playdate `pdxinfo` test reads the new bundle id.

## Completion notes

Done as above.
