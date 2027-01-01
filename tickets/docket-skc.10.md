---
id: docket-skc.10
title: "Add native Rust docket guard for destructive-shell checks and blocking new Python scripts"
type: feature
status: open
priority: 2
parent: docket-skc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-31
closed: null
close_reason: null
---

## For you
The genuinely useful safety checks from `removal-check.py` live natively in `docket` (pure Rust, zero Python), plus a guardrail that blocks agents from adding new `.py` scripts to repos without explicit opt-in.

## Why now
Owner decided on 2026-12-31 to rip out all Python guard hooks (`agents/claude-hooks/` and `pi/house-guard/` Python adapters), keep only the useful destructive-shell safety net inside `docket` proper, and prevent agents from shoving new Python scripts into Rust/Elixir repos.

## Touches
- New `docket guard` subcommand in `crates/docket-cli` + core logic in `crates/docket-core`:
  - Reads PreToolUse hook JSON on stdin (supporting Claude Code, Codex, Pi, and Antigravity payload shapes) and denies:
    - Destructive git: `git reset --hard`, `git clean -f`, `git branch -D` / `-d -f`, broad `git checkout -- .` / `git restore .`
    - Direct pushes to `main` or `master`
    - `pkill -f` / `pkill --full` and `killall`
    - Bare `rm` (directing to `/usr/bin/rm`)
    - Creating or writing new `.py` files (Edit/Write tools) or staging/committing new `.py` files unless the repo explicitly opts in via `docket.toml` (e.g. `allow_python = true`)
- `docket check`: also refuse newly added `.py` files (matching how `docket check` enforces the document layout) unless allowed in `docket.toml`.
- Unit and CLI integration tests in Rust covering every allow and deny case.

## Leaves alone
- All the old docket-policing handcuffs (`docket-owner.py`, `merge-approval.py`, `lint-approval.py`) — those are deleted, not ported.
- Existing tracked `.py` files already in git (only newly added `.py` files are blocked, unless `allow_python = true`).

## How to check
- `scripts/gate.sh` passes.
- Piping test PreToolUse payloads to `docket guard` denies `git reset --hard`, `git push origin main`, `pkill -f`, bare `rm`, and creating `foo.py`, while allowing normal commands and edits.
- `docket check` refuses a newly added `.py` file in a repo without `allow_python = true` and passes when removed.

## Risk or cost
Low; additive Rust subcommand and `docket check` rule. Once landed, `dot-y89` and `sk-7ky` switch all harnesses to `docket guard` and delete the Python hooks.

## Visual change
No
