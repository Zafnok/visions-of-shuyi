---
id: "1437"
title: The game names its repositories under ibasho-corp
type: infra
milestone: "Engine: carve"
model: haiku-4.5 / gpt-6-luna
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-11-30
---

# 1437 — The game names its repositories under ibasho-corp

## Context

On 2026-11-30 Nick moved the game, its private assets repository, the
writer's mirror and Shuyi Engine from his account `Zafnok` into the
GitHub organization `ibasho-corp`. GitHub redirects the old names over
HTTPS and the API, but not over SSH: the deploy-key checkout of the
private assets repository (`PRIVATE_ASSETS_KEY`) at
`Zafnok/visions-of-shuyi-assets` now fails with "Repository not found",
so every CI job that reads the private files is red (run 46517959560,
Story mirror). `release.yml` also checks
`github.repository == 'Zafnok/visions-of-shuyi'`, so a real release
would skip keeping its debug file private.

## Nick input

None.

## Scope

**In:**
- The private assets action's and `changes.yml`'s checkout of the assets
  repository (the failing CI).
- Every workflow's repository name: `private-land.yml`, `release.yml`
  (`DEBUG_FILES_REPO` and the repository check), `story-kit.yml`,
  `story-mirror.yml`, `ci.yml` (the engine status), `engine-watch.yml`.
- The engine's git URL in `Cargo.toml`, `Cargo.lock` and `deny.toml`
  together, `crates/xtask/src/engine.rs`, `crates/engine-watch`
  (`ENGINE_REPO`), `crates/tools/src/story_import.rs` (`MIRROR`,
  `ASSETS`), the private repository's URL in `shuyi.ron`, and the tests
  that name them.
- The living documents and the game's own skills that link the
  repositories (`AGENTS.md`, `README.md`, `docs/`, `THIRD_PARTY_ASSETS.md`,
  `tickets/README.md`, `tools/story-mirror/files.txt`, `content-change`,
  `engine-change`, `story-import`, `work-ticket`).
- SonarCloud, which Nick moved too: organization `ibasho-corp`, project
  `ibasho-corp_visions-of-shuyi` (`sonar-project.properties`,
  `tools/sonar-triage/sonar-triage.ps1`, the README badges).

**Out (do not do):**
- `story_import.rs`'s `OWNER`: it is Nick's login (`Zafnok`), who
  approves the writer's pull requests, not a repository owner.
- The app id `com.zafnok.visionsofshuyi`: optional, Nick's call before
  launch.
- History: done tickets, ADRs, research, the friction log and the pin
  ledger keep the names they had; the old links redirect.
- `LICENSE` (Nick's call) and the engine's skill pack (`shuyi-*`, copied
  at the pin).

## Acceptance criteria

- [x] No workflow, tool, manifest or living document names
      `Zafnok/visions-of-shuyi*` or `Zafnok/shuyi-engine`.
- [x] `Cargo.toml`, `Cargo.lock` and `deny.toml` agree on the engine's URL.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the existing tests that name the engine's URL and the mirror
  (`engine-watch`, `xtask` gates, `check_script`) read the new names.

## Completion notes

Done as above. The engine's own rename is the engine repository's PR.
