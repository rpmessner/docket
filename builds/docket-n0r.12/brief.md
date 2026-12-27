# Brief: docket-n0r.12

## This build
- Ticket: docket-n0r.12
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.12-started-by on fix/docket-n0r.12-contract-started-by
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.12-started-by
- Base: b5ff03021482e96b665b3a695fdb2765091e33ba
- Report: ~/dev/utils/docket/builds/docket-n0r.12/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
docket-n0r.12: `docket contract --json` declares `started_by` in `launcher_fields["ready --go"]`, and a test proves every field `docket ready --go --json` can emit is declared there.


## Read first
- `AGENTS.md`; `docket show docket-n0r.12` in `~/dev/utils/docket`.
- `crates/docket-core/src/consumer_contract.rs` (`launcher_fields`, around lines 23 and 113) and where the `ready --go` field list is built.
- Where docket-n0r.4 added `started_by` to the ready rows (search `started_by` in `crates/docket-cli/src` and `crates/docket-core/src`).


## Tickets
docket-n0r.12

## Skills
- `tdd`: a test that serializes a ready row with every optional field present, including `started_by`, and checks each key is declared in `launcher_fields["ready --go"]`. Red first, then declare the field.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Declare only fields `ready --go` really emits. Don't rename anything.


## Scope and boundaries
- Small. Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`.
- Running siblings: docket-q9m.1 and docket-q9m.2 (both add contract entries: keep your change to the `ready --go` list), docket-vbd (stalled), docket-n0r.5 (window).


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
Small.
- The new test fails before the fix and passes after.
- Gate: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.12 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report at the report path in the `pr` skill's format, then `## Review notes`. Send `[docket-n0r.12 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.12 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.12-started-by. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
