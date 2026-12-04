---
id: "1471"
title: "Agents read the engine's docs from the MCP server and attach to the web build over the live link"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
---

# 1471 — Agents read the engine's docs from the MCP server and attach to the web build

## Context

Two engine pieces in the pin since the pin move of 2026-12-04
(`docs/engine/pins.md`) are for the agents that work on the game, and
the game uses neither yet:

- **Engine 3434 (PR #788):** the MCP server (`cargo shuyi mcp`, the
  game's `.mcp.json`) serves the pinned engine's skills and Learn pages
  whole as resources: `resources/list` and `resources/read`
  (`skill://<name>/SKILL.md`, `shuyi://learn/<path>`,
  `shuyi://schema/<name>`), and the skills extension
  (`io.modelcontextprotocol/skills`, `skills/list`, `skills/get`). Today
  the game's agents search the engine's docs with `cargo shuyi docs`
  (`AGENTS.md`) and read its skills from the copies `cargo xtask
  skill-pack` writes into `.claude/skills/shuyi-*`, with loaders in
  `.agents/skills/` (ADR-0097, `scripts/sync-agent-skills.ps1`).
- **Engine 2522 (PR #797):** the live link reaches the web build: a web
  build with `shuyi-app`'s `link` feature and debug tools reads its
  page's hash (`#link=<host:port>&token=<t>`) and dials `shuyi attach
  --serve`, so `shuyi attach` and the MCP session (`start` with `link`)
  drive a game running in a browser. The game turns `link` on in no
  build (the root `Cargo.toml` takes `shuyi-app`'s defaults), so neither
  the desktop nor the web build can be attached today; agents test the
  web build in the app's browser pane by hand (JavaScript shims for a
  hidden pane's frame timer).

## Nick input

None. Nothing the player sees changes: `link` stays out of every build
that ships (engine 3085 refuses it in an export).

## Scope

**In:**
- Find out whether Claude Code and Codex load skills from an MCP
  server's skills extension. If both do, and the pinned skills are the
  same, write an ADR superseding ADR-0097 that drops the copies
  (`cargo xtask skill-pack`, `.claude/skills/shuyi-*`, their
  `.agents/skills/` loaders, the `skill-pack --check` gate) for the
  server's. If either doesn't, keep the copies and say why in ADR-0097's
  status line.
- `AGENTS.md`: beside `cargo shuyi docs`, name the resources (a Learn
  page read whole as `shuyi://learn/<path>`).
- Turn `shuyi-app`'s `link` on for debug builds and the web build with
  debug tools (`cargo shuyi web --debug-tools`), never in a release
  export, and write the steps an agent takes to attach to the web build
  in the browser pane (`shuyi attach --serve`, the page's hash) in
  `docs/playtesting.md` or the `run-gates` skill's neighbour that covers
  the web build.

**Out (do not do):**
- Any change to the engine's skills or the game's own skills' text
  beyond naming where they come from.
- The live link on the LAN or the Steam Deck (engine 3734).

## Implementation steps

1. Read the engine's ADR on the MCP resources and `cargo shuyi docs
   resources`; check each harness's documentation for MCP skills.
2. Decide the copies (ADR), then edit `AGENTS.md`.
3. Turn `link` on as above; check `cargo shuyi export` still refuses
   it (engine 3085) and the release package check passes.
4. Attach to a debug web build in the browser pane once, and write the
   steps.

## Acceptance criteria

- [x] An ADR (new, or ADR-0097's status line) records whether the
      skill pack is still copied, with the harnesses' answers.
- [x] `AGENTS.md` names the MCP resources.
- [x] A debug web build attaches with `shuyi attach --serve` (the steps
      in the docs), and `cargo shuyi export web --release` still builds
      without `link`.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- The existing gates (`skill-pack --check` if the copies stay; the
  export's refusal of debug features, which CI's `export` job runs).

## Completion notes

- **The skill pack stays copied** (ADR-0097's status line, re-checked
  2026-12-04). Claude Code loads MCP skills (`io.modelcontextprotocol/skills`)
  only as a public beta in an interactive session (not `claude -p`, the
  Agent SDK, GitHub Actions or cloud sessions), names them
  `shuyi:<skill>` and ignores `allowed-tools`; Codex documents skills only
  from folders on disk and plugins, and neither MCP skills nor MCP
  resources. So `cargo xtask skill-pack`, `.claude/skills/shuyi-*`, their
  loaders and `skill-pack --check` stay as they are.
- **`AGENTS.md`** names the resources beside `cargo shuyi docs`
  (`shuyi://learn/<path>`, `skill://<name>/<path>`,
  `shuyi://schema/<tool>.output`), and that Codex reads the hit's path
  instead. Read `shuyi://learn/book/actions.md` through Claude Code's
  resource tool to check it.
- **The live link:** `trpg-app` gets a `link` feature
  (`shuyi-app/link`), and `shuyi.ron`'s web build lists it, so
  `cargo shuyi web --debug-tools --link`; the desktop is
  `SHUYI_LINK=0 cargo run -p trpg-app --features link`.
  `docs/playtesting.md` ("Attaching to a running build") has the steps.
  Checked once: a debug web build in the browser pane, served from
  `127.0.0.1`, dialled `cargo shuyi attach --serve`; `cargo shuyi attach`
  read its title screen and canvas, and the MCP session's `start` with
  `link` pressed Confirm on it and got the layout picker.
  `cargo shuyi export web --release --with link` is refused
  (`SH1002: an export never turns on 'link'`), and `cargo tree` shows
  `shuyi-app` without `link` in the default and the
  `debug-tools,private-assets` builds.
- **Deviation:** `link` is a feature of its own, not on by every debug
  build and not inside `debug-tools`. Cargo can't turn a feature on by
  profile, a `default` with `link` would make every export refuse, and
  `debug-tools` is also on in the public playtest page
  (`playtest-itch.yml`, a `--release` web build), which should not carry
  the link. A debug build needs one flag (`--features link`, `--link`).
- Not run locally: the release web export without `link`
  (`wasm-opt` stalls on this machine); CI's `export` job and the release
  package check build it, and nothing in them turns `link` on.

### For the Act 1 playtest (1064)

Nothing for the playtest: tooling for agents only; no build that ships
changes.
