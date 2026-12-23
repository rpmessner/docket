# Brief: docket-nwi.47

## This build
- Ticket: docket-nwi.47
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.47-contract-fields on feat/docket-nwi.47-contract-fields
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.47-contract-fields
- Base: 03b2287146e21dcca586da861c2ffe0367a9da0c
- Report: ~/dev/utils/docket/builds/docket-nwi.47/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Do docket-nwi.47. Consumer contract v1's `launcher_fields` lists every docket field that dispatch actually reads today and that exists on main. Then the skills declaration (sk-xr6.73) checks clean, and a docket change that drops one of those fields fails the contract check before install.


## Read first
- `AGENTS.md`; `docket show docket-nwi.47` in `~/dev/utils/docket`. The body lists the fields from sk-xr6.73, and the notes list fields other tickets add.
- `crates/docket-core/src/consumer_contract.json`, its tests, and the README section on the consumer contract (when a change needs a new version and snapshot).
- What dispatch really reads, read-only, in the skills repo: `~/dev/utils/skills/skills/dispatch/scripts/` (`go-state.py`, `launch.py`, `closeout.py`, `instruct.py`, `loop_record.py`). For each field, cite the script and line in the report. Don't edit the skills repo.


## Tickets
docket-nwi.47

## Skills
- `tdd` at the contract seam: the existing contract tests. A field removed from docket's output must fail the check.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- List only fields that are on main now (base 03b22871 or later; it includes nwi.33's redeem fields and nwi.41's `stalled.slot_waits`) and that dispatch reads today.
- Fields from unmerged pull requests (docket-nwi.34, nwi.44, nwi.46, 1ph.11, p9m.19.13's `held_by`) are left out of this ticket. List them in the report under "Add after merge", each with its ticket, so they can be added when they land and dispatch reads them.
- Adding entries to `launcher_fields` within v1: follow the README rule. If it requires a version bump and snapshot, stop and tell me before bumping, because every consumer would then need updating.
- Don't change the fields themselves, the guard-hook consumer or pickup values.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- Your base is `main`. The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running sibling: docket-p9m.19.16 (slot ranking). Reviewed and publishing: nwi.48 (`consumer_contract.rs` warning, not the field list) and many others.
- Protected files (lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`) need owner approval: ask first. If `scripts/test_consumer_install.py` or `scripts/updater_checks.py` would need edits, stop and tell me.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Contract tests pass with the new entries, and a test shows that removing one listed field fails the check.
- The report lists each added field with the dispatch script and line that reads it, plus the "Add after merge" list.
- Gate, run from the main checkout with `closeout.py gate`: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
- Report sent as `[docket-nwi.47 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.47 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.47-contract-fields. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
