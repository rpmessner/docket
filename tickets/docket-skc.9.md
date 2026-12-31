---
id: docket-skc.9
title: "Stop wiring agy-hook.py / house-guard and drop guard-hook contract checks"
type: chore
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
Docket stops requiring or generating `pi/house-guard` / `agy-hook.py` / `docket-owner.py` hook configs, so deleting all Python guard hooks in `dotfiles` and `skills` works cleanly with zero guard hooks.

## Why now
Owner decided on 2026-12-31 to tear out all Python guard hooks across Claude Code, Pi, Codex, and Antigravity. Today `docket-core` still checks for `agy-hook.py`, `check-file.py`, `docket-owner.py`, `block-dangerous-shell.sh`, and `block-sensitive-commit.sh` before allowing Antigravity chats/coordinators or discovering `agy`/`codex` models, and generates `.agents/hooks.json` pointing to them.

## Touches
- `crates/docket-core/src/herdr/owner_chat.rs` and `crates/docket-core/src/herdr/agy_coordinator.rs`: remove `guard()`, `guard_available()`, `REQUIRE_APPROVAL`, and `install_guard()`'s `pre_tool_use` hook wiring (keep `session_start` if still needed for terminal registration, or drop `.agents/hooks.json` pre-tool-use entirely).
- `crates/docket-core/src/settings/model_defaults/catalog.rs`: discover `agy` and `codex` models directly from installed CLIs without checking `pi/house-guard/agy-hook.py` or `codex-hook.py`.
- `crates/docket-core/src/consumer_contract.rs` / `docket guard`: stop requiring `guard-hook.json` consumer-contract declarations during install.
- Update related tests (`owner_chat`, `agy_coordinator`, `model_defaults`, `consumer_contract`).

## Leaves alone
- Docket's own server-side / CLI validation (e.g. `docket pull show`, `docket check`).
- `docket-skc.1` and `docket-skc.2` if already in flight (reconcile against whichever lands first).

## How to check
- `scripts/gate.sh` passes.
- `rg "agy-hook\.py|codex-hook\.py|docket-owner\.py|check-file\.py|block-dangerous-shell|block-sensitive-commit" crates/` returns no hits.
- Antigravity chat/coordinator launch and `docket model-defaults show` work with no `pi/house-guard` or `~/.claude/hooks/` installed.

## Risk or cost
Low; removes external hook coupling so hooks can be deleted cleanly without failing closed.

## Visual change
No
