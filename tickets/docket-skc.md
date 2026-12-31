---
id: docket-skc
title: "Clean up Python glue, dead scripts, and vestigial code in docket"
type: epic
status: open
priority: 2
parent: null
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
Docket stops routing Rust code, tests, and installs through Python scripts, and drops thousands of lines of abandoned Python and pre-board-cutover compatibility code.

## Why now
An audit found Rust code in `docket-core` shelling out to inline Python (`runpy`) against a deleted script (`model_fallback.py`), Rust `cargo test` spawning Python CLI tests, a 1,619-line unused `agent_user.py` still running on every gate, dead `closeout.py` matching in `gate_locks.rs`, and `Command::new("date")` for formatting today's date.

## Touches
- `crates/docket-core/` (`catalog.rs`, `owner_chat.rs`, `legacy_hold.rs`, `repository.rs`)
- `crates/docket-platform/` (`gate_locks.rs`, `lib.rs`)
- `crates/docket-cli/tests/` and `crates/docket-window/`
- `scripts/` (dead Python/shell scripts and install wrappers)

## Leaves alone
- Build-limit/slot/collision deletion (tracked in `docket-uba.17.7` — *Delete the build limit code*).
- Check-in/updater/enrollment deletion (tracked in `docket-uba.17.9` — *Delete check-ins and automatic updates*).
- `scripts/lint_floor.py` and `scripts/guard_text.py` (active gate checks).

## How to check
- Each child ticket passes `scripts/gate.sh` and removes its targeted Python glue or dead code.
- `docket check` passes after all children close.

## Risk or cost
Low per child; each cleanup is isolated and independently reviewable.

## Visual change
No
