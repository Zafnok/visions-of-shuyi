# The engine: Shuyi Engine

Nick, 2026-10-14: split an open-source, general 2D engine out of this
codebase; the game stays paid and is built on it. He chose plan B and
the name **Shuyi Engine**, and the engine has its own public repository
under MIT OR Apache-2.0: [`ibasho-corp/shuyi-engine`](https://github.com/ibasho-corp/shuyi-engine).

The engine's code was carved out in this repository's `engine/` folder
(tickets 1102–1118 and 1154) and moved to the engine's repository with
its history on 2026-10-19 (ticket 1131). This repository has no engine
code now: the game depends on the engine's crates by a git revision.

## Working with two repositories

- **The pin.** `shuyi-engine.rev` names the engine commit the game builds
  with. The same commit is the `rev` of each `shuyi-*` crate in the root
  `Cargo.toml`'s `[workspace.dependencies]`, and the source of each in
  `Cargo.lock`. `cargo xtask engine-pin <commit>` moves all three (and
  with no commit, pins the commit the local checkout is at, once it is
  on the engine's `main`). CI's `cargo xtask engine-pin --check` fails when they disagree.
- **The skill pack** (ADR-0097, ticket 1192). The engine's skills
  (`shuyi-*`, its `skills/`) are copied into `.claude/skills/` at the
  pin, beside the game's own: `cargo xtask skill-pack` writes the pack
  the pinned `shuyi-cli` embeds, after a pin move, and CI's `cargo xtask
  skill-pack --check` fails on a copy that isn't the pin's. Never edit a
  `shuyi-*` skill here: a gap in one is an engine ticket.
- **The engine watcher** (ADR-0096, ticket 1190) moves the pin at a pace
  everyone can see. `.github/workflows/engine-watch.yml` runs when the
  engine's `main` moves (the engine dispatches it, engine#2031) and
  hourly as a backstop. It lists the engine PRs past the pin
  (`crates/engine-watch`; `cargo xtask engine-pin --report` runs it
  here) and sorts them into *Breaking*, *Unblocks*, *New for games* and
  *Nothing for the game*. **A move is due** when one of them changes the
  public API (the engine's `api:` label, engine#2030, or else a `pub`
  line in a public crate's `src/`, or a `Breaking:` line), unblocks a
  game ticket (it moves an engine ticket an open game ticket's
  `blocked_by` or an `// engine-friction:` marker names into the
  engine's `tickets/done/`), or changed engine code more than 48 hours
  ago. It then keeps one open issue labelled `engine-pin`, which is its
  own ticket, worked by the
  [`engine-pin`](../../.claude/skills/engine-pin/SKILL.md) skill: one PR
  that pins the engine's `main`, fixes the breaks on the game side,
  decides each *New for games* row (`adopt → NNNN` or `not for the game`)
  and writes the move's section in **the ledger,
  [`pins.md`](pins.md)**. `engine-pin --check` fails when the ledger's
  last section isn't the pin, a row has no decision, or an adoption
  names no ticket, so a ticket's own pin move (`engine-change` §3.6)
  writes its section too.
  The marker has a second use (ticket 0193): code that waits to *move*
  to the engine, not a workaround, is marked
  `// engine-friction: engine#NNNN, moves (game MMMM deletes it)`, MMMM
  the game ticket that deletes it once the engine has it. The watcher
  reads it like any marker (the words after the id change nothing).
  `cargo xtask pr-size` (its hook and the CI step) warns a PR that edits
  a marked item, from the marker's line through the first later line at
  its indentation that is `}` or ends with `;` (on a file's first line,
  the whole file), so the engine ticket
  hears of the change while it is still being written and MMMM gets a
  dated line. It never fails a check.
- **The local checkout.** Over the 30 days before the move, 24 of the 83
  game PRs merged since `engine/` existed changed it (29%; 24 of all 332
  merged PRs in those 30 days), so the engine's API is still moving and
  one working copy should edit both sides (ADR-0063 §8):
  - `cargo xtask engine` clones the engine at the pin into `shuyi-engine/`
    (git-ignored; a checkout that is there already is fetched and left
    where it is) and writes `.cargo/engine-patch.toml`, a `[patch]` that
    `.cargo/config.toml` includes when it exists. The game then builds on
    the checkout: edit the engine there, commit and push it from there.
  - While the patch is on, `Cargo.lock` names the checkout instead of the
    pin. `cargo xtask engine --off` takes the patch away and writes the lock
    for the pin again: do it before committing the game. CI never has the
    patch, and `engine-pin --check` fails on a lock that names a checkout.
  - The checkout is a workspace of its own (the game's `Cargo.toml`
    excludes it): `cargo test --workspace` inside it runs the engine's
    tests, and the engine's `run-gates` skill is its gates.
- **`cargo shuyi`** is `cargo run -p trpg-tools -- shuyi`: the engine's
  tools (`shuyi-cli`) with this game's `frame-png`, `lang-status` and
  session, in the game's tool program (ADR-0129).
- **The MCP server** (`cargo shuyi mcp`, ticket 1181) is registered in
  `.mcp.json`: its tools are `cargo shuyi`'s operations and a session that
  keeps the game running between calls (`start`, `step`, `scene`,
  `frame_png`, `events`, `reset`, `stop`; the engine's `docs/contract.md`).
  In a worktree session the first `start` builds that worktree's tool
  program and holds the call until the build ends (1m 44s on Nick's
  machine, 2026-11-27); Claude Code sends no other `shuyi` call until it
  answers, so a `step` waits behind it. The server can answer a task at
  once instead (engine ADR-0159, ADR-0162), but only on the 2026-07-28
  protocol to a client that declares the tasks extension, and Claude Code
  connects on 2025-11-25 without it (ticket 1394).
- **The boundary** is the repository wall now: the engine can't name a
  game crate it can't see. `check-engine-boundary` (1102) retired with the
  move.

### The session's scenes

`cargo shuyi scene` and the MCP server's `scene` read the top screen of
the stack that has a scene, skipping screens above it that have none
(Options over the map reads the map), and change nothing: no frame runs
and no random number is drawn (`crates/tools/src/game_tools/scene.rs`,
tickets 1181 and 1202). `screen` is always the top screen. A town's shop
and Camp are found before the world map below them, whose copy of the
campaign is stale while they are open. With none of them on the stack the
answer is an error naming the top screen.

Places, shops, units and events go by their ids, with the shown name
beside them (`name`); nothing comes from cells, glyphs or colours. Every
kind but `grid map` adds `stack`, the screens' names, bottom first.

| `kind` | Screen | `data` |
| ------ | ------ | ------ |
| `grid map` | `battle` (1181) | `turn`, `phase`, `units`, `fallen`, `down`, `escaped`, `outcome`; `text` is the map scene |
| `world map` | `world_map` | `map`; `at` (the campaign's place) and `army` (where it is drawn, mid-walk too); `cursor`; `walking`; `chapter`; `gold`; `places` (the shown ones in the map's order: `id`, `name`, `kind` `story_battle`/`side_quest`/`fixed_skirmish`/`town`/`capital`/`delve`/`empty`, `open`, `cleared`); `roads` (open ones, `[from, to]`); `random_groups` (the saved groups by place: `battle`, `level`, `size`, `seed`, `reward`); `open` (below) |
| `town shop` | `town_shop` | `town` (the place's id), `shop` (its kind, `Vendor`), `shop_index` (its place in the town's list), `name`, `tab` (`buy`/`sell`/`repair`), `deals` (`item`, `name`, `count`, `gold`, `enabled`), `focus`, `selling` (`count`, `max` of a sale asked about), `asking_special`, `gold`, `stock` |
| `camp` | `camp` | `section` (`supports`/`events`/`leave`), `focus` (`sections` or `list`), `row` (the focused row while in the list), `list` (its title), `rows` (each `unit`, `talk` with `unit`, `partner`, `rank`, `new`, or `event`, by id, with its `name`), `sections` |

The world map's `open` is `null`, or the list open over it: `list` is
`menu`, `find` or `town`, with its `title`, `rows` (the shown text) and
`focus`. A town of several shops lists them over the map before any shop
screen opens: `town` is the town's id and `shops` its shops' kinds, in the
list's order; choosing one opens the `town shop` scene.

## Changing the engine from the game

A game ticket that needs the engine changed follows the
[`engine-change`](../../.claude/skills/engine-change/SKILL.md) skill: first check it is
really engine work (ADR-0063 §5 and the leak test), then either an engine PR
now (squash-merged) and a game PR that moves the pin, or an
engine ticket, a marked workaround and a game follow-up `blocked_by:
["engine#NNNN"]` (ticket 1152). Engine work never makes the game wait.

| Here | What |
| ---- | ---- |
| [`feasibility.md`](feasibility.md) | The report: can we, what it costs the game, what I recommend (ticket 1101) |
| [`boundary.md`](boundary.md) | Every module of the game: engine, tactics kit, game, or mixed; the couplings to cut (written before the carve; paths under `engine/` are now the engine repository's) |
| [`friction.md`](friction.md) | The engine-friction log: every time game code came out far bigger than the job, and what we did about it ([ADR-0092](../adr/0092-engine-friction-game-code-far-bigger-than-the-job-triggers-a-review.md), the `engine-friction` skill) |
| [ADR-0063](../adr/0063-an-engine-and-a-game-one-boundary-now-two-repositories-later.md) | The split: one boundary here, then the code moves to the engine's repository after the carve (done, 1131) |
| Tickets 1102–1118, 1154, 1131, 1151–1153, 1157–1172 | The carve, the move, then living with two repositories, and what the first friction sweep filed (`tickets/`) |

| In the engine's repository | What |
| -------------------------- | ---- |
| [`README.md`](https://github.com/ibasho-corp/shuyi-engine#readme) | The crates, the first example (Hello, Grid), how a game depends on them |
| [`docs/carve.md`](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/carve.md) | What moved from here, layer by layer, and the ticket that moved it |
| [`docs/decisions.md`](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/decisions.md) | Nick's answers, verbatim: plan B, the name, public, the license, formats as plugins, what is parked |
| [`docs/ROADMAP.md`](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/ROADMAP.md) | The carve, the MVP (parity with the game), after the MVP, parked |
| [`docs/adr/`](https://github.com/ibasho-corp/shuyi-engine/tree/main/docs/adr) | Engine ADRs. This repository's proposals 0064–0067 are its 0003–0006. "engine ADR-NNNN" in this repository means these |
| [`tickets/`](https://github.com/ibasho-corp/shuyi-engine/tree/main/tickets) | 1119–1129, 1132–1135 and 1140–1150 moved there with their numbers; new ones from 2001 |
