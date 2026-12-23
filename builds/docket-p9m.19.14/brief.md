# Brief: docket-p9m.19.14

## This build
- Ticket: docket-p9m.19.14
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-p9m.19.14-records-pr on fix/docket-p9m.19.14-records-footprint
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.19.14-records-pr
- Base: 789724f366defaddba99ff5bf38ef57c21681bc4
- Report: ~/dev/utils/docket/builds/docket-p9m.19.14/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-p9m.19.14. An open pull request that only changes `tickets/` (a records PR) must not block a code build as `unknown_footprint`. Its changed files are known, and they can't overlap code paths. Real case, 2026-12-22: foreman's fm-0v5.8 (job new) was refused with verdict `unknown_footprint`, candidate true, blocker rpmessner/foreman#23 at 71eca6b. That PR changes six files, all under `tickets/`.


## Read first
- `AGENTS.md`; `docket show docket-p9m.19.14` in `~/dev/utils/docket`.
- `crates/docket-core/src/slots/collision/` (footprints, pull claims, verdicts) and `crates/docket-core/src/slots/collision/git.rs`. Check where an open pull's footprint becomes unknown.
- The merge guard's `records_only` classification (find it with `rg records_only crates/`). Reuse it if it fits, rather than a second definition of "records".
- `.agents/skills/verify-collisions/SKILL.md` and its model; keep the model in step with any change to pull footprints.


## Tickets
docket-p9m.19.14

## Skills
- `tdd` at the CLI seam: `docket capacity --json` with the existing fake forge and Herdr fixtures used by `crates/docket-cli/tests/slots.rs`.
- `verify-collisions`, `code-review`, `verify-before-claiming`.


## Decisions already made
- An open pull request whose changed-file list is known from the forge has a known footprint: those paths. A `tickets/`-only footprint doesn't overlap a code build.
- Unknown stays unknown when the forge can't list the files, or for builds with no commits yet.
- A code PR that overlaps still blocks, with `exact_overlap` as today.
- docket-p9m.19.15 (a records PR flips a carried ticket to in_review) is a separate ticket. Don't fix it here.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- Your base is `main` (789724f3). The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings: docket-p9m.19.13 (collision-held jobs shown in capacity and ready; same collision area, keep edits local), docket-c9s.4, docket-mrx, nwi.36 and nwi.38 (gating). Reviewed and publishing: nwi.33, nwi.34, nwi.45 and nwi.46 (`slots/reading.rs`).
- Protected files (lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`) need owner approval: ask first.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Red then green tests:
  - a tickets/-only open PR doesn't block a Go code build;
  - an overlapping code PR still blocks;
  - a PR whose files can't be listed stays unknown.
- Gates, run from the main checkout with `closeout.py gate`, in this order:
  1. `env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh`
  2. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
- Report sent as `[docket-p9m.19.14 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.14 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-p9m.19.14-records-pr. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
