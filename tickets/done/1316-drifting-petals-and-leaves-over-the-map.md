---
id: "1316"
title: "Drifting petals and leaves over the map"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["0096", "1314"]
blocks: ["1064"]
nick_input: answer-first
completed: 2026-11-28
---

# 1316 — Drifting petals and leaves over the map

## Context

Nick (2026-11-22): "that effect Stardew Valley has for like petals
flowing on screen, we should have some effects similar." 0096 decides
which effects, where, and how dense; 1314 gives targets a graphics tier.

The engine has no particles yet: parked engine tickets 2103 (particles:
emitters as data, seed plus time) and 2370 (weather ambiences: particles,
an overlay and a loop sound). Motion is computed from the time alone
(`shuyi-animate` skill); the rules never see it (`core` knows nothing of
the look, ADR-0038), so play records and bots are unchanged.

**From 1314 (done, ADR-0131):** a skin reads the tier from
`ctx.platform.graphics` (`GraphicsTier`; the Playdate is `Reduced`).
Each effect carries a `trpg_content::motion::Motion`: `lowest: Full` and
`stills: {Reduced: (show: Nothing), Minimal: (show: Nothing)}`, with
`todo: "..."` where 0096 wants a lighter Playdate version. Hand the
effects to `motion::check` in the content test
`every_moving_look_names_its_stills` (its `TODO(1316)`), beside 1315's
tile rows. The particle cap
per tier, if one is needed, is a field of the effect's data (ADR-0131
Consequences), not a fourth tier. Preview with `cargo shuyi frame-png
--graphics reduced`.

## 0096's answer (2026-11-24)

`docs/design/look-and-feel.md`, *Moving tiles and effects*:

- **Kinds:** petals, leaves (green and autumn), snow, ash, fireflies.
  **Battle map only**; density per chapter later (1370–1377). The
  Playdate shows none.
- **Art:** ByteWright's *Weather Overlays* (`assets-private/library/
  bytewright/effects/weather-overlays/`): seamless looping overlays
  (`overlays/<group>/<name>_16px.png` with each loop's frames and timing
  in its `.json`; fireflies add their light). The mockups tiled them over
  the whole map. These are pre-drawn loops, not emitters: check whether
  the engine particles in scope are still needed for them, or whether a
  tiled animated overlay is enough (the engine half shrinks to that).
- Never drawn per pixel by the game (Nick: "the leaves is a good idea but
  looks poorly implemented").

## Nick input

**Answer first:** 0096. Nothing to check after merge: verified by tests,
`frame-png` pictures and the bench; what's left to judge in play goes on
1064's checklist.

## Scope

**In:**
- Engine (`engine-change`): particles as data, each particle's place a
  pure function of seed and time, drawn as sprite items from an asset
  file; a cap on count from the target's tier (1314).
- Game: an effect file per kind 0096 chose (petals, leaves…) in
  `assets/` (with the art from the bundle or a credited free pack, never
  drawn per pixel), and a map's chapter data naming its effect
  (`content-change` for the private chapters).
- The map skin draws it over the terrain and under the UI; it pauses with
  idle motion off.
- Fallback: none on `Reduced` and lower tiers, with a `TODO` if 0096
  wants a lighter Playdate version.

**Out (do not do):** weather that changes rules (rain lowering hit);
sounds (1332); effects on screens 0096 didn't name; bursts on hits
(1333) and touches and creatures on the map (1334), which play drawn
flipbooks and don't need this ticket's engine particles (1323,
2026-11-27); each chapter's pick (1370–1377).

## Implementation steps

1. Engine particles (or confirm at the pin), with tests at fixed times.
2. Effect data format in the game; one effect per 0096's answer.
3. Chapter data's `effect` field; Chapter 1's set per 0096.
4. Skin drawing; tier cap; idle motion.
5. `frame-png` strips; `cargo shuyi bench` on desktop and web.

## Acceptance criteria

- [ ] A test: the same seed and time give the same particles.
- [ ] A test: the Playdate tier draws no particles.
- [ ] Chapter 1's map shows its effect in `frame-png` strips in the PR.
- [ ] `cargo shuyi bench` within budget on desktop and web.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: particle positions from seed and time; effect data loads.
- Look: the skin's sprite items at fixed times.

## Lesser targets

Off below `Full` (1314). GBA: no target.

## Completion notes

**Done** ([ADR-0137](../../docs/adr/0137-drifting-effects-are-drawn-loops-tiled-over-the-map.md)):

- **No engine particles: a tiled drawn loop is enough** (the question
  0096 left at the pin). Each of ByteWright's overlays is a seamless
  frame sheet whose every leaf the artist animated; the game lays copies
  of the frame side by side over the map. Engine 2103 and 2370 stay
  parked; the engine half shrank to nothing.
- **An effect file per kind** in `assets/effects/` (`trpg_content::effect`,
  format in its `README.md`): `petals_spring`, `leaves_summer`,
  `leaves_autumn`, `snow_light`, `ash`, `fireflies` (`glows: true`).
  Each says its sheet, frame size, frames across, frame count, speed
  (the pack's `.json`) and its `Motion` (`Nothing` on `Reduced` and
  `Minimal`). The sheets are bought art, in the private repository's
  `game/effects/` (its pull request, landed by this one's merge; pin
  file `assets-private.d/t1316-drifting-effects.rev`), credited
  (`credits.ron`, `THIRD_PARTY_ASSETS.md`). A build without them loads
  the files and draws nothing; the bought-art test checks each has its
  sheet. The stills check (`every_moving_look_names_its_stills`) reads
  them (its `TODO(1316)` gone).
- **A battle file names its effect**, `effect: "leaves_summer"`, look
  data beside `ambience`; the loader checks the name. The debug Quick
  Battle names the test effect (`assets-test/effects/test_drift`, two
  specks in 4 frames), so the picture look shows one without the art.
- **Where the loop stands** is `Effect::placed(seed, t_ms)`, a pure
  function: the frame at the art's speed from the seed's own point of
  the loop, and the tiling shifted by the seed's own amount. The seed is
  the battle id's hash, so a battle always looks the same and two
  battles with one effect differ.
- **The sprite skin paints it** (`map_view/sprite/drift.rs`) in the
  units painter's `paint_over`: over the ground and the units, under the
  cursor, the threat and edge arrows and every window. Laid from the
  map's corner, so it scrolls with the map; cut at the map's edges; in
  the map's light unless it glows; bigger at each zoom. Nothing below
  `Full` (the Playdate) and on the glyph looks; held at time 0 with
  idle motion off. The battle view carries it beside the scene
  (`BattleView::drift`, `MapSkin::paint_drifting`).

**Deviations:**

- **Chapter 1 names no effect yet.** Step 3's "Chapter 1's set per
  0096": 0096 settled the palette, not each map's pick, and this
  ticket's *Out* leaves each chapter's pick to 1370–1377; 1362 asks
  Nick for Chapter 1's. So the strips show the debug Quick Battle's test
  map in the picture look, with three of the effects swapped in for the
  picture only (ADR-0118: no real map in a committed picture). 1370 sets
  Chapter 1's in one line of its battle file.
- **No particle cap per tier**: an effect is all or nothing per tier
  (ADR-0131 said a cap is a field only when needed). Density is the
  art's; a chapter that wants less picks a lighter loop of the pack
  (`snow_light` against `snow_heavy`) or, when 1362 asks for it, an
  opacity field.
- **Fireflies don't add their light.** The pack draws them with
  `"blend": "add"`; the engine's sprites have no adding blend, so they
  are drawn over the ground, unshaded at dusk and night. An engine blend
  for sprites would fix it (not filed: an engine ticket waits for
  Nick's OK).
- **The rewind screen shows none**: it browses the battle's past, and
  its view is its own (`RewindScreenView`). Talk scenes over the map,
  camp and the world map show none, as 0096 said.
- **The bench can't see it:** the bench's build has no bought art and
  plays the glyph look (`docs/targets.md`), where nothing drifts. The
  effect costs two to six sprite items a frame on a 20 × 12 view (a
  frame covers 16 × 16 tiles) and one texture made the first time it is
  drawn (4096 × 1536 at most, the engine's largest side).

**Friction:** estimate 300, measured 307 (1.0×); signals: workaround yes
(outcome 3, game-side, accepted: the kit's scene has no slot for a look
over the whole map, so the battle view carries the effect; a row in
`docs/engine/friction.md`), third copy no, budget no. **PR size:**
estimate 1,200, measured 1,552.

### For the Act 1 playtest (1064)

Nothing for the playtest yet: Chapter 1 names no effect until 1370 (after
1362's pick). Once it does, judge by playing: whether the effect reads
well over the units (the agent's starting rule: it drifts over them, under
the cursor and the windows), whether the art's density suits the map, and
fireflies drawn without their added glow.
