---
id: docket-skc.4
title: "Port Python CLI integration tests (commands.py, inbox_pty.py) to Rust"
type: chore
status: closed
priority: 2
parent: docket-skc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-31
closed: 2026-12-31
close_reason: "Retry PR #732 at unchanged head f4d5bd669. The first combined gate exceeded 15 minutes during an unchanged linked-store test. Run every gate.sh check separately, with the repository gate-slot helper for heavy Cargo checks, then validate ticket records."
---

## For you
Running `cargo test` in `docket` no longer requires Python 3.11+ or shells out to Python test harnesses to verify Rust CLI contracts.

## Why now
`crates/docket-cli/tests/read.rs` spawns `python3 tests/commands.py` and `crates/docket-cli/tests/inbox.rs` spawns `python3 tests/inbox_pty.py` during `cargo test`, with additional standalone Python test scripts (`differential.py`, `corpus.py`, `answered_fixture.py`) scattered across `crates/`. Writing Rust CLI tests in Python adds indirection, slows down test feedback, and couples `cargo test` to Python.

## Touches
- Port `crates/docket-cli/tests/commands.py` assertions into Rust integration tests in `crates/docket-cli/tests/`.
- Port `crates/docket-cli/tests/inbox_pty.py` to Rust (or a small Rust PTY helper) and remove the `python3` spawn from `inbox.rs`.
- Delete `commands.py`, `inbox_pty.py`, `differential.py`, `crates/docket-core/tests/corpus.py`, and `crates/docket-window/fixtures/answered_fixture.py` once covered or confirmed unused.

## Leaves alone
- `crates/docket-cli/tests/updater.rs` (deleted in `docket-uba.17.9`).
- `scripts/lint_floor.py` and `scripts/guard_text.py`.

## How to check
- `scripts/gate.sh` passes.
- `rg "python3" crates/` returns no hits in `crates/docket-cli/tests/` (outside updater if `docket-uba.17.9` hasn't landed yet).

## Risk or cost
Low; pure test refactor with identical CLI contract coverage.

## Visual change
No
