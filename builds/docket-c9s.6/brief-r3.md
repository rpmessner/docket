# Brief: docket-c9s.6

## This build
- Ticket: docket-c9s.6
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-c9s.6-queue-hint on feat/docket-c9s.6-queue-hint
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-c9s.6-queue-hint
- Base: b0731817059d58c9b8c74145e63ee9b9914a483e
- Report: ~/dev/utils/docket/builds/docket-c9s.6/report-r3.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Build the owner's pick for docket-c9s.6, "Separate hint". On an unapproved ticket's Work approvals row, today's Queue counts stay, and a muted line under them says what approving it now would do: "If approved now: #3 in line", start at once, or stay blocked. An approved ticket keeps its real place. A forecast never reserves a place. Ticket: `docket show docket-c9s.6`.


## This round
The pictures match the pick. Two things before I accept:

1. **Cost.** Forecast only the tickets the Work approvals rows actually show (the "Needs your decision" list), not every approvable or blocked unapproved ticket in the repository: this repo has hundreds of Backlog tickets, and a full rank per ticket per poll could stall the window. Then measure: time the window's slot read with and without forecasts against a copy of a real repository's tickets (read-only; for example run the read in a test against a temporary copy of `~/dev/utils/docket/tickets`, never writing to the main checkout), and put both numbers in the report. If the forecast read adds more than about 100 ms per poll, say so and propose the cap.
2. **Base moved.** docket-1ph.16 and docket-nwi.56 merged; a picture pull request is stopped at push when its capture predates the base. Merge cached `origin/main` (it should contain "Merge pull request #575"; if not, tell me), resolve conflicts narrowly (docket-c9s.7 also touches `go/view/context.rs` but isn't merged yet), recapture the four changes with before = the merged main and after = your final head, and update `Captured:` and the manifest.

Rerun verify-slots and the final gate once, then send `[docket-c9s.6 report] PATH`.

## Read first
- `builds/docket-c9s.6/report.md` in the main checkout: the design round's findings, the row copy and fallbacks (its `evidence/design-pack.md`), and the "Preview proposal" (reuse `reading::read_with_collisions` with a hypothetical approval against the same settled snapshot; share prepared state so it isn't one full replay per row, and mind the quadratic `ahead` lists). Its prototype is on branch `archive/design/docket-c9s.6-queue-preview`; guide only, don't merge.
- The picked design: `docket question show docket-q-51cf7aa76330f6bc --json`.
- The Work approvals rows in `crates/docket-window/src/` and the slot reading in `crates/docket-core/src/slots/`.
- `docs/coordinator.md` is the coordinator's; don't edit it.


## Tickets
docket-c9s.6

## Skills
- `tdd`, red first: a core test that the forecast for a hypothetical approval matches where the real ranker puts the ticket once approved (free slot -> starts, busy -> #N in line, blocked -> stays blocked), and that computing it appends nothing to the journal and reserves nothing. A window input test for the muted line on unapproved rows and its absence on approved rows.
- `verify-slots` (the forecast reads the slot ranker) and `verify-before-claiming`.


## Decisions already made
- Exactly as pictured: today's counts unchanged, the muted 12 px hint line below; no badge or grant colour.
- The forecast is computed as data and never writes.


## Scope and boundaries
In: the forecast read, the Work approvals row, tests. Out: grant rules and the ranker's behaviour.
Running siblings: docket-1ph.16 (Answered history, delivery state), docket-c9s.7 (Work approvals Origin lines, same rows: expect overlap in the row code; keep your change narrow and say which files overlap), docket-xg4.49 when it starts. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`.


## Browser checks
None.


## Design
docket-c9s.6 docket-q-51cf7aa76330f6bc d545f2d616d9d7bfe98b8d070ef152d4bfa193a6a0e860cecbfe987688fbb857 Separate hint

## Done when
- The tests above fail before and pass after; verify-slots passes.
- Recapture the four pictured changes with the same names (slot-free-1198-dark, slot-free-658-light, would-wait-1198-dark, would-wait-658-light), before = main and after = your head. Private headless Sway, made-up data, launcher.json seeded only in the fixture home. Crop tightly. Write `builds/docket-c9s.6/evidence/manifest.json` with absolute paths, and give `Captured: <main> <head>`.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.6 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the red and green test names, the pictures, and `## Review notes`. Send `[docket-c9s.6 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-c9s.6 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-c9s.6-queue-hint. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
