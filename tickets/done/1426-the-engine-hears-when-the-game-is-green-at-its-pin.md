---
id: "1426"
title: "The engine hears when the game is green at its pin: CI on main sets a visions-of-shuyi status on the engine commit the game pins"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: setup
completed: 2026-11-28
---

# 1426 — The engine hears when the game is green at its pin

## Context

Nick decided on 2026-11-28, in engine ticket 3528, that an engine release
waits until this game, pinned to that exact engine commit, builds and
passes its tests, and that a machine checks it. His words: "Yes,
machine-checked" (engine `docs/decisions.md`, *the first release's
guards*).

The two halves, linked both ways:

- **This ticket:** when CI passes on this repository's `main`, it tells
  the engine, by setting a commit status on the engine commit that
  `shuyi-engine.rev` pins.
- **engine#3551**
  (`github.com/Zafnok/shuyi-engine/blob/main/tickets/open/3551-a-release-waits-for-the-games-green-report.md`):
  `cargo xtask game-green <commit>` reads that status, and the engine's
  release workflow (engine#2005) refuses a commit without a green one.
  It waits for this ticket.

Today the engine starts this repository's `engine-watch.yml` on every
push to its `main` (engine#2031), but nothing goes the other way. The
engine can't see whether the game is green at a commit.

## Nick input

**Setup**, Nick's own clicks. An agent never makes a token or changes a
setting. The session writes these steps, checked against GitHub's pages
on the day, in its PR body, and checks the result read-only after:

1. At `https://github.com/settings/personal-access-tokens/new`, make a
   fine-grained token: resource owner `Zafnok`; *Only select
   repositories*: `Zafnok/shuyi-engine` alone; repository permission
   *Commit statuses*: *Read and write*, and nothing else; an expiry of a
   year.
2. At `https://github.com/Zafnok/visions-of-shuyi/settings/environments`,
   *New environment* `engine-status`; under *Deployment branches and
   tags*, *Selected branches* with `main` only; add the environment
   secret `ENGINE_STATUS_TOKEN` with the token.
3. Before the token expires, make a new one the same way and replace the
   secret.

Until the secret exists, the job prints a notice and passes, as the
engine's `notify-dependents.yml` does without its token.

## Scope

**In:**
- **A job in `.github/workflows/ci.yml`, `engine-status`,** after
  `ci-result`, only on a push to `main`:
  - `if: always() && github.event_name == 'push' && github.ref ==
    'refs/heads/main'`, so a red run reports too;
  - `environment: engine-status`, `permissions: {}`, no checkout: it
    reads `shuyi-engine.rev` with `gh api` at `github.sha`;
  - it sets the status with `gh api --method POST
    repos/Zafnok/shuyi-engine/statuses/<pin>`, with `context:
    visions-of-shuyi`, `state: success` when `ci-result` passed and
    `failure` otherwise, `target_url` the run's URL, and a
    `description` naming this repository's commit;
  - everything through `env`, never interpolated into the script; zizmor
    passes;
  - with no `ENGINE_STATUS_TOKEN`, a `::notice::` and exit 0. A failure
    to set the status is a warning, never a red `main`.
- **The context's name, `visions-of-shuyi`,** is the one engine#3551
  reads. A comment in the job says so and links engine#3551.
- **The `engine-pin` skill:** one line saying that a pin move that lands
  green on `main` reports to the engine on its own, and that an engine
  release waits for it.

**Out (do not do):**
- The engine's check and its release workflow: engine#3551 and
  engine#2005.
- A status on any commit but the pinned one, or from a PR's run. A PR
  isn't `main`, and its pin may not merge.
- Moving the pin. That stays the `engine-pin` skill's work.

## Implementation steps

1. Read `ci.yml`'s `ci-result` job: what it needs, and how it fails.
2. Add `engine-status` (Scope), and the line in the `engine-pin` skill.
3. Hand Nick the setup (*Nick input*). After he says done, check that the
   environment exists (`gh api
   repos/Zafnok/visions-of-shuyi/environments/engine-status`) and, after
   the merge, that the engine commit the game pins has the status (`gh
   api repos/Zafnok/shuyi-engine/commits/<pin>/statuses`). Paste both in
   the completion notes.
4. The `run-gates` skill.

## Acceptance criteria

- [ ] After a push to `main` with a green `ci-result`, the pinned engine
      commit has a `visions-of-shuyi` status `success` linking the run.
- [ ] A red `ci-result` on `main` sets `failure` on it.
- [ ] Without the secret, the job passes with a notice.
- [ ] zizmor passes on the changed workflow.
- [ ] The completion notes name the context and the states, for
      engine#3551.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None of Rust. The first push to `main` after the setup is the test:
  its status on the engine, read with `gh api`, is in the completion
  notes.

## Completion notes

- **`engine-status`**, a job in `.github/workflows/ci.yml` after
  `ci-result`, runs on every push to `main`, red runs too (`if: always()
  && github.event_name == 'push' && github.ref == 'refs/heads/main'`),
  in the `engine-status` environment with `permissions: {}` and no
  checkout. It reads `shuyi-engine.rev` at `github.sha` with `gh api`
  (the run's own token: the repository is public) and sets a commit
  status on `Zafnok/shuyi-engine` at that commit.
- **For engine#3551:** context **`visions-of-shuyi`**; state
  **`success`** when `ci-result` passed, **`failure`** for any other
  result (failure, cancelled, skipped); `target_url` the run's URL;
  `description` `visions-of-shuyi <12 hex> on main is green at this
  pin` (or `red (ci-result: <result>)`). The game never sets `pending`
  or `error`.
- Without `ENGINE_STATUS_TOKEN`: a `::notice::` and exit 0. A pin it
  can't read, a pin that isn't 40 hex, or a status call that fails: a
  `::warning::` and exit 0, never a red `main`.
- The `engine-pin` skill says a green pin move on `main` reports on its
  own and that an engine release waits for it.
- zizmor (`--min-severity medium`, as CI runs it): no findings.
- Deviation: none. The setup and the read-only checks after it are in
  the PR body; the environment check and the first status on the pin go
  in the PR's comments once Nick has done the setup and the PR merged.
- **Setup, done by Nick on 2026-11-28.** The token never expires (Nick's
  choice), so the setup's step 3, the renewal, doesn't apply. If it is
  ever revoked, the job warns and `main` stays green. Checked read-only:

  ```text
  $ gh api repos/Zafnok/visions-of-shuyi/environments/engine-status
  {"deployment_branch_policy":{"custom_branch_policies":true,"protected_branches":false},
   "name":"engine-status","protection_rules":[{"type":"branch_policy", ...}]}
  $ gh api .../environments/engine-status/deployment-branch-policies
  {"name":"main","type":"branch"}
  $ gh api .../environments/engine-status/secrets
  {"created_at":"2026-11-29T01:07:43Z","name":"ENGINE_STATUS_TOKEN"}
  ```

  The status on the pin can only be read after the merge: the first push
  to `main` is the test (`gh api
  repos/Zafnok/shuyi-engine/commits/<pin>/statuses`).
- Nothing for the playtest: CI only.
