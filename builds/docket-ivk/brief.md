# Brief: docket-ivk

## This build
- Ticket: docket-ivk
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-ivk-gates-json on fix/docket-ivk-gates-json
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-ivk-gates-json
- Base: 3d5e5f8e448db275bdadbfc3ab6ef33d63c7da5e
- Report: ~/dev/utils/docket/builds/docket-ivk/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
docket-ivk: `closeout.py publish`'s change documents leave out a build's `gates.json`, the same as loop.md, evidence and gate-fail-*.log.


## Read first
- `AGENTS.md`; `docket show docket-ivk` in `~/dev/utils/docket`.
- `publish_document` in `crates/docket-core/src/pull/merge_types/gate_carry.rs` (about lines 40-49) and its tests.


## Tickets
docket-ivk

## Skills
- Seam: `publish_document`. Red first: a test where a build folder with gates.json publishes without it; then make it pass.
- `tdd`, `code-review`, `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Only the filter changes. Which documents publish adds stays the same.


## Scope and boundaries
- Small. Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings: docket-n0r.5 (design round, window code), docket-std (research note), docket-n0r.4 (regating).


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
Small.
- The new test fails before the fix and passes after.
- Gate: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, recorded with `closeout.py gate`.
- Report at the report path in the `pr` skill's format, then `## Review notes`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-ivk --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-ivk-gates-json. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
