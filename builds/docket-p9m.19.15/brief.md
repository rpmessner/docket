# Brief: docket-p9m.19.15

## This build
- Ticket: docket-p9m.19.15
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-p9m.19.15-records-review on fix/docket-p9m.19.15-records-review
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.19.15-records-review
- Base: 789724f366defaddba99ff5bf38ef57c21681bc4
- Report: ~/dev/utils/docket/builds/docket-p9m.19.15/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-p9m.19.15. A ticket whose file only rides a records pull request (one that carries `tickets/<id>.md` but isn't that ticket's build PR) must not get pickup `in_review`. Real case, 2026-12-22: foreman's records PR rpmessner/foreman#23 (six files, all under `tickets/`) made `docket ready --go` report fm-0v5.8 as `in_review`. So its next build stalled until the owner approved the records PR.


## Read first
- `AGENTS.md`; `docket show docket-p9m.19.15` in `~/dev/utils/docket`.
- The pickup projection behind `docket ready --go` (find where an open pull request makes a ticket `in_review`; start with `rg -n in_review crates/`), and how a pull request is tied to a ticket: its branch, its `Tickets:` line, or the files it carries.
- The merge guard's `records_only` classification (`rg records_only crates/`), for how docket already recognises a records PR.


## Tickets
docket-p9m.19.15

## Skills
- `tdd` at the CLI seam: `docket ready --go --json` with the existing fake forge fixtures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- A pull request counts as a ticket's review only when it's that ticket's build PR: its branch belongs to the ticket's build, or its `Tickets:` line names it. Carrying `tickets/<id>.md` alone doesn't count.
- A build PR that also carries other tickets' files still makes only its own tickets in_review.
- Don't change the collision footprint rules here: docket-p9m.19.14 is building that, and the owner is deciding whether `tickets/` and `builds/` paths count for collisions at all.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- Your base is `main` (789724f3). The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings: docket-p9m.19.13 (held builds shown in ready --go, which touches the same pickup projection: keep your change small and local), docket-p9m.19.14 (records PR footprints), docket-nwi.48, docket-mrx and nwi.36.
- Protected files (lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`) need owner approval: ask first.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Red then green tests:
  - a records PR carrying `tickets/A.md` leaves A not in_review, so A can be granted;
  - A's own build PR still makes it in_review;
  - a build PR carrying another ticket's file doesn't make that ticket in_review.
- Gate, run from the main checkout with `closeout.py gate`: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
- Report sent as `[docket-p9m.19.15 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.15 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-p9m.19.15-records-review. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
