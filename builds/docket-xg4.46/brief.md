# Brief: docket-xg4.46

## This build
- Ticket: docket-xg4.46
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-xg4.46-new-screen-before on fix/docket-xg4.46-new-screen-before
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.46-new-screen-before
- Base: 4b438090dfa7922a3cd327c71baa33ab37d7cbaa
- Report: ~/dev/utils/docket/builds/docket-xg4.46/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A pull request for a brand-new screen can publish: where the approved design option has no before picture for a change, a Before cell marked new passes docket's body check and the window's design review. Where the approved option does have a before, an empty or "new" Before is still refused. Then docket-1ph.4 (phone inbox), gated and waiting on exactly this, can publish.


## Read first
- `AGENTS.md`; `docket show docket-xg4.46` in `~/dev/utils/docket`.
- `crates/docket-core/src/design_review.rs`, around the `["Before", "After"]` loop that reports "missing" for an empty Before cell unconditionally; `docket pull check-body` and where the window runs the same review.
- How the other side writes it: the dispatch closeout manifest accepts `"before": "new"` and writes the Change table from it (`~/dev/utils/skills/skills/dispatch/scripts/closeout.py`, read only). The refusal seen at push on 2026-12-21: "docket-1ph.4/queue: Before: missing" for all seven changes; `builds/docket-1ph.4/pr.md` in the main checkout is the real body to test against.


## Tickets
docket-xg4.46

## Skills
- `tdd` at `docket pull check-body` and the design review function: a failing test first for a body whose change has no before in the approved proposal and a Before cell marked new (passes after), and tests that stay refused: the approved option has a before and the cell is empty; the cell says new but the proposal has a before; an After is missing.
- `verify-before-claiming`.


## Decisions already made
- Accept an explicitly new Before only when the approved proposal's change has no before. The locked approval recheck keeps covering every side that exists.
- Match the exact cell text closeout writes for a new screen; read it from closeout.py rather than guessing, and say in the report what the accepted spelling is.
- No change to how design questions are filed or to the 16-picture rule.


## Scope and boundaries
- `crates/docket-core/src/design_review.rs`, the check-body command and the window's use of the review, with their tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (4b438090), the work branch again; it does not yet contain today's merges, including #492 (the Change list, which reworked how pull request pictures are reviewed). Before you start, merge the old branch tip so you build on the current review code: `git merge origin/feat/docket-dnc.37.3-split-desk` (cached ref, 87e8c8a9; no conflicts in a trial). When I tell you main moved, merge main before the final gate.
- Running siblings: footer (docket-c9s.2, docket-xg4.29), macOS menus (docket-e8q), Herdr reads (docket-c9s.5), document reader (docket-7h9). None touches the design review.


## Browser checks
None.


## Design
None: nothing a user sees changes


## Done when
- The tests above pass, and `docket pull check-body` run from your build against `builds/docket-1ph.4/pr.md` no longer reports "Before: missing" for its seven new-screen changes (say exactly how you ran it; don't publish anything).
- Final gate from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.46 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-xg4.46 report] PATH` with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.46 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-xg4.46-new-screen-before. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
