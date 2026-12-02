---
id: "1202"
title: Expose world map town and camp state through the existing scene tool
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: high
status: done
blocked_by: ["1181", "1007", "1008", "1003"]
nick_input: none
completed: 2026-12-02
---

# 1202 — World map, town and camp data in scene

## Context

Game PRs #483 and #495 shipped the world map and random training groups;
#477 expanded camp. The 2026-11-01 audit found that the game's CLI/MCP
scene adapter (`crates/tools/src/game_tools.rs`, `scene`) still requires a
`BattleScreen`, so those screens answer "no battle on screen".
Ticket 1181 intentionally covered battles only; this expands that adapter
as gameplay has expanded, without claiming an unmet 1181 criterion.

The engine's existing `Headless::with_scene` and `Scene::data` already
accept arbitrary plain data. Screen `campaign()`/`view()` methods hold
this game's meaning. This needs no new engine operation or game concepts
in the engine (ADR-0063, ADR-0054).

**The hook chain** (2026-11-16, either order): if 1275 (the forge) lands first, the town-shop scene data includes the Forge tab's rows and its `note`. If 1281 lands first, the world-map scene includes the delve mark, and after 1279 the hunt's and the rival column's marks.

## Nick input

None. Tests inspect scene/state data. No new UI or design decision, and
no check after merge. This tool integration does not block Act 1 content.

## Scope

**In:**
- World-map scene kind/text/data: stable place ids, army and cursor place,
  shown/open/cleared places, traversable roads and current random groups
  (level/size/seed where already public campaign state), plus active menu.
- Town-shop scene data from the shop's current campaign/view: town/tab,
  focused deal, gold/stock and confirmation state. Camp scene data from
  its campaign/view: current section/list/focus and available entries.
- The world map's internal `Open::Town` chooser is distinct from a
  `TownScreen` shop: while the map is topmost, expose the chooser's town,
  available shops and focus before any shop screen is pushed.
- Dispatch by the top supported screen before falling back to a battle
  below it, so a covered map's stale campaign is not reported as the
  active town/camp state. Include screen/stack identity in the result.
- Deterministic, documented scene shapes and integration tests through
  the same callback that CLI and MCP already use.

**Out (do not do):**
- New tools, MCP protocol, UI, skins, key bindings or changes to the engine.
- Revealing hidden story places or unreached content to a player-facing
  UI. The developer scene reports currently shown places and actual
  campaign state; it does not invent future random rolls.
- Generalizing every screen or adding a debug command API.
- Browser captures (0141), architecture goldens (0142) and bot record
  stamps (1195). Either order works; these tests use a local session and
  existing test content, not those tickets' new infrastructure.

## Implementation steps

1. Read `scene`, the existing session tests, and world-map/town/camp
   `campaign()` and `view()`. Extend the game adapter using its existing
   JSON construction pattern. Add small read-only game screen accessors
   only where ids/focus cannot be obtained from existing plain state.
2. Give each supported scene a stable kind and JSON fields, recording
   them in the existing tools/development documentation. Use ids for
   programmatic identity and optional displayed labels separately; do
   not infer behavior from cells, glyphs, pixel positions or colors.
3. Dispatch using `h.top_screen()` and supported screen types. Handle a
   town or camp above the map before the map itself, and keep the
   existing battle scene shape/behavior intact. For other unsupported
   screens retain an explicit limit naming that screen.
4. Extend `game_tools` session tests using the existing test-world-map
   debug route: read scene, travel, enter a town, make one deal, leave,
   save/reload, and read scene again. Open camp and change focus; assert
   that its returned scene is camp, not the map beneath it.
   Include a town with several shops: read its internal chooser while
   the world map is still topmost, then enter one shop and assert the
   scene kind/data changes to that active shop.
5. Add a random-group fixture from 1008 to check stable ids and saved
   state. Read scenes repeatedly without stepping and prove the calls
   do not mutate state or advance RNG. Exercise CLI/MCP through the
   existing shared session adapter rather than writing another protocol.

Expected size: about 100–180 production lines, judged against 1181's
76-line scene/session adapter, plus integration tests; under 1,200
changed lines including docs and this ticket's move.

## Acceptance criteria

- [x] `scene` succeeds on world map, town shop and camp with the correct
      active scene kind and screen identity; an overlay does not return
      stale underlying-map data.
- [x] World-map data identifies army/cursor, open/cleared places and
      current saved random groups; the travel/town/save/reload script's
      scene values agree with campaign state before and after reload.
- [x] A town deal changes gold/stock in its scene immediately; camp
      focus/entries match its view. Repeated reads leave state/RNG equal.
- [x] A multi-shop town's chooser reports town/shop ids and focus while
      the world map is still topmost, then reports the actual shop scene
      after selection; the chooser is not mistaken for a `TownScreen`.
- [x] Existing battle scene tests pass with their shape unchanged;
      unsupported screens still explain the actual limit.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: shared session callback across world map, town and camp;
  travel/deal/save/reload and overlay priority, using existing test assets.
- State assertions: random-group identity, no mutation on scene reads,
  and unchanged battle output. Protocol transport tests stay engine-owned.

## Completion notes

**Scene fields.** The game's scene callback moved to
`crates/tools/src/game_tools/scene.rs`. It reads the top screen of the
stack that has a scene, skipping screens without one (Options over the
map reads the map), so a town's shop and Camp come before the map below
them. Kinds: `grid map` (1181's battle, shape and screen unchanged),
`world map`, `town shop` and `camp`. `screen` is always the top screen;
the new kinds add `stack`. The fields are in `docs/engine/README.md`,
*The session's scenes*. With none of them on the stack, the error names
the top screen (its wording now lists the four, not only a battle).

- World map: `map`, `at`/`army`/`cursor`, `walking`, `chapter`, `gold`,
  the shown `places` by id (name, kind, open, cleared), the open `roads`,
  the saved `random_groups` by place, and `open`: the menu, the Find
  list or a town's list of its shops (town id, shop kinds, title, rows,
  focus) while the map is still on top.
- Town shop: `town` (the army's place, where every town opens), `shop`
  kind and `shop_index`, `tab`, `deals` by item id, `focus`, a sale
  being asked about, `gold`, `stock`.
- Camp: `section`, `focus` (sections or list), `row`, the list's
  title, and `rows` by unit, talk or event id with their shown names.

**Accessors.** `WorldMapScreen::opened` (new, with the `Opened` enum)
says which list is open over the map and the chooser's town;
`army_at` became public. The town and Camp screens needed none: their
`campaign()`, `shop()`, `tab()`, `deals()`, `section()`, `rows()` and
`view()` already said it all.

**Tests** (`crates/tools/src/game_tools/tests.rs`):
`the_session_reads_the_world_map_a_towns_shops_and_camp` drives the
session (`Trpg.session`, the callback CLI and MCP use) from the debug
menu's Test world map: the map, Millbrook's chooser with the map on top,
the Vendor's scene, a potion bought (gold and stock at once), back on the
map, its menu, Camp over it. `the_world_maps_scene_agrees_with_its_campaign_across_a_reload`
travels, saves, puts 1008's saved random group (`test_random_meadow`,
level 4, size 4, seed 42) in the save, loads it from the title and checks
the scene against the campaign each side, repeated reads leaving the
campaign (its RNG included), the frame and the scene equal; then Camp's
scene against Camp's view. `a_screen_with_no_scene_says_so` covers the
title, the debug menu and Options over the map. 1181's battle test and
the bench scenarios' tests pass unchanged.

**Deviations.** The save/reload part reads the callback on a Harness
rather than through `Session`, because a save has to be edited in the
profile's store and a new launch made from it; the dispatch, chooser,
deal and Camp checks go through `Session`. The test world map's
campaign has no RNG yet (`rng: None`), so "RNG unchanged" holds by the
whole campaign comparing equal.

Friction: estimate 140, measured 255 (1.8×), under 2×.

Nothing for the playtest: a developer tool's read of existing state; no
gameplay rule or look changed.
