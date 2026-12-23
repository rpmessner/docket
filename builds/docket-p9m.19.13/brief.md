# Brief: docket-p9m.19.13

## This build
- Ticket: docket-p9m.19.13
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-p9m.19.13-held-visible on fix/docket-p9m.19.13-held-visible
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.19.13-held-visible
- Base: 789724f366defaddba99ff5bf38ef57c21681bc4
- Report: ~/dev/utils/docket/builds/docket-p9m.19.13/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-p9m.19.13. A Go ticket held back by collision enforcement shows why: `docket capacity --json` lists it in `waiting` with its verdict and blockers, and `docket ready --go` gives it a pickup naming the collision instead of `unclaimed`. Today it shows `free: 1`, `waiting: []`, `next: []` and pickup `unclaimed`. The reason exists only as `collision` lines in `~/.local/share/docket/wait-history.jsonl`.


## Read first
- `AGENTS.md`; `docket show docket-p9m.19.13` in `~/dev/utils/docket` (it quotes the real journal lines from 2026-12-22).
- `crates/docket-core/src/slots/reading.rs` (where collision verdicts are computed and logged), `crates/docket-core/src/slots/collision*`, `crates/docket-cli/src/capacity.rs`, and the pickup projection behind `docket ready --go`.
- `docs/specs/build-slots.md` and the collision spec under `docs/specs/` for the verdict kinds: `exact_overlap`, `unknown_footprint`, `unavailable_roster`.


## Tickets
docket-p9m.19.13

## Skills
- `tdd` at the CLI seam: `docket capacity --json` and `docket ready --go --json` with the existing fake Herdr snapshot and forge seams, and the collision fixtures used by the slot tests.
- `verify-collisions` (`.agents/skills/verify-collisions/`): this changes how collision verdicts reach the slot read. Run it, and keep its model in step if the projection changes.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Additive JSON only. Each held job gets a waiting entry with a reason object: `kind` (the verdict kind) and, where known, `blockers` (source ticket, head, paths). Name the field once and keep it stable. It's the contract docket-nwi.47 consumes. No existing field changes meaning.
- `ready --go` gets a distinct pickup for a collision-held ticket (for example `held_by_collision`), not `unclaimed` and not `waiting_for_slot`. The `why` names the blockers.
- Unknown footprint and unavailable roster each get their own reason. An unavailable roster says the forge roster couldn't be read, not that files overlap.
- The collision rules don't change: the same jobs stay held.
- No window change in this ticket (Visual change: No). A window display is a later ticket.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- Your base is `main`. The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running and queued siblings: docket-nwi.33, docket-nwi.34, docket-nwi.45 and docket-nwi.46 (reviewed, publishing, all in `crates/docket-core/src/slots/reading.rs`); docket-nwi.38 (gate order); docket-c9s.4 (window). Keep your `reading.rs` edits small and local; publish merges main.
- Protected files (lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`) need owner approval: ask first.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Red then green tests at the CLI seam for each of the three verdict kinds, plus a test that a job that isn't held is unchanged.
- In the report, give the JSON contract (exact field names and shapes) for docket-nwi.47.
- Gates, run from the main checkout with `closeout.py gate`, in this order:
  1. `env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh`
  2. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
- Report sent as `[docket-p9m.19.13 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.13 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-p9m.19.13-held-visible. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
