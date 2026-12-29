# Brief: docket-8xg.1

## This build
- Ticket: docket-8xg.1
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-8xg.1-pause on feat/docket-8xg.1-pause
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-8xg.1-pause
- Base: 43983ed51171a6f97ae3330a7b3390f7f45b991b
- Report: ~/dev/utils/docket/builds/docket-8xg.1/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-8xg.1: build Pause and Resume for an epic or ticket, as the owner picked. Nothing new starts while it's paused, the approval stays, and builds already begun finish. Its products are the pause record and the answer to "is this paused, by what, and until when", which docket, its slot line and coordinators all read.


## Read first
- `AGENTS.md`; `docket show docket-8xg.1` (its checklist is the acceptance list) and `docket show docket-8xg` in `~/dev/utils/docket`.
- Spec `docs/specs/triage.md` (decisions 7 to 11, 13, 18, 21, 24 and 25; checks 3, 4 and 6) and design pack `docs/specs/triage.design.md` (the pause state model and its rules).
- The approved pictures: question docket-q-bef269be82d29432, option A, pinned at `e7e567a547fa67b0c3bfc8468da4a05614e2cb6c` under `docket-8xg.1/<change>/A-<change>.png`. The design round's prototype is archived as `archive/design/docket-8xg.1-pause` (commit 96f1d2ce), with its report at `builds/docket-8xg.1/report.md`. Port the working layout; build the behaviour properly.
- `docs/specs/controls.md` decision 15: Pause sits beside Approval until docket-euh.5 moves it behind "⋯".
- Slot ranking and grants (docket-core `slots/`), `ready --go` and `stalled` pickups, holds (which stay separate from pauses), and the owner-only command guard used by other owner verbs.
- Dispatch's readers of `ready --go --json` and `stalled --json`: `~/dev/utils/skills/skills/dispatch/scripts/go-state.py` and `launch.py`. Read them only.


## Tickets
docket-8xg.1

## Skills
- `tdd`: the pause as an explicit state machine (`docket-fsm`), per `principles` → state-machine-skeleton, with the design pack's states and rules as the table.
- Check 3 for a ready, a blocked and an unapproved ticket, and for one added to the epic after the pause. Check 4: a pause until a ticket or epic is done ends by itself, across projects.
- A granted but unstarted slot goes back. A paused ticket whose build has begun can still get its next round.
- The question's counts are right.
- An agent is refused and nothing changes (check 6).
- `ready --go --json` and `stalled --json` report the pause, and a paused ticket is never offered a slot or counted as stalled.
- `codebase-design`; `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- The owner picked A: build as drawn. Match the pictures; any unavoidable difference needs a question first.
- Pause is owner-only, in the window and as a CLI verb. Coordinators' holds are unchanged. Move to Backlog also ends a pause.
- Running builds, fix rounds and merges continue.
- If dispatch needs a change to read pauses, report exactly what. Don't edit skills here.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Create new files with the write tool, then change them with the edit tool. If a cargo build's sccache clients sit at zero CPU with no rustc child for 10 minutes, stop only your own command by PID and rerun it with `RUSTC_WRAPPER=` in its environment.
- Captures only in a private headless Sway with made-up data, never the owner's real window.
- Running siblings: docket-z06 (refusal codes; new owner-only refusals should use its codes if it has merged by then, otherwise note them), docket-nwi.67 (slot history), docket-4a0, and docket-n0r.8. Open PRs: #647 (new control look; it changes the buttons in these pictures, so expect a merge round and recapture), #642, #632, #633, #648, #644 (ticket state pickups, which touch `ready`/`stalled`).
- This touches slots and grants: run the verify-slots and verify-collisions checks.


## Browser checks
None.


## Design
docket-8xg.1 docket-q-bef269be82d29432 3d67b265a05f54c7d5363fd311a6b8c436d7506bc23e79cd5393fa0e762c0a8c A: build as drawn


## Done when
- The tests above pass and were seen failing first.
- Before and after captures for all six changes at the picked width, theme and data: ticket-approved-1600, pause-question-1600, epic-paused-1600, ticket-paused-1600, paused-until-1600, resumed-1600. Compare each with the picked A picture and name every difference. Write the PNGs and `manifest.json` (change names `docket-8xg.1/<change>`) to the main checkout's `~/dev/utils/docket/builds/docket-8xg.1/evidence/`. Put a `Captured: <base> <head>` line, with full commits, in the report.
- Final gates, recorded from the main checkout, in this order:
  `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-8xg.1 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' --gate 'timeout 900 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash .agents/skills/verify-slots/verify-slots.sh' --gate 'timeout 900 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash .agents/skills/verify-collisions/verify-collisions.sh'`
- Report with `## Review notes`, `## Try it`, and what dispatch needs to change. Send `[docket-8xg.1 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-8xg.1 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-8xg.1-pause. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
