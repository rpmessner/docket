# Brief: docket-nwi.65

## This build
- Ticket: docket-nwi.65
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.65-capacity-holders on research/docket-nwi.65-capacity-holders
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.65-capacity-holders
- Base: 3b2a074c235abd938ca3ba306c6e18086bc645a3
- Report: ~/dev/utils/docket/builds/docket-nwi.65/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-nwi.65: when build-slot capacity was full in the first live week, show what held each slot (working turns, launching and starting reservations, grants not yet redeemed) next to the configured total. This is the first next step from docket-nwi.63, before anyone changes totals or rules.


## Read first
- `AGENTS.md`; `docket show docket-nwi.65` and `docket show docket-nwi` in `~/dev/utils/docket`.
- docket-nwi.63's note `notes/2026-12-27-research-slot-wait-tails.md` and its report `builds/docket-nwi.63/report.md` (main checkout). The note's PR may not be merged yet: read it from the nwi.63 worktree under `~/dev/utils/docket-worktrees/` (branch `research/docket-nwi.63-wait-tails`) if it isn't on main.
- docket-nwi.22's note `notes/2026-12-27-check-build-slots-live-week.md` and its projection script, the same way.
- Spec `docs/specs/build-slots.md`; the capacity journal and slot history code in docket-core (read-only).


## Tickets
docket-nwi.65

## Skills
- Analysis: no code changes. If you find a bug, describe it with evidence and stop.
- `diagnosing-bugs` for method; `verify-before-claiming` for every figure.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Read-only, on a snapshot copy under `/var/tmp`. Change no slot records, grants, holds or limits.
- Use the same week (2026-12-20 16:01:42Z to 2026-12-27 16:01:42Z, exclusive) and the same snapshot as docket-nwi.22 and docket-nwi.63, so figures compare.
- If working turns dominate, say what spreading approval and finishing bursts would change, before any question of a different total. Don't propose rank-tier changes on this evidence.
- No machine names, work-project names or paths in the note.


## Scope and boundaries
- Stay in this worktree and branch; never push. Temp files under `/var/tmp`. Create new files with the write tool, then change them with the edit tool.
- Running siblings: docket-nwi.66 (why 22 grants lapsed, the same history: read-only too, so no clash), docket-nwi.64, docket-boo.2, docket-boo.3, docket-n0r.16, docket-n0r.8.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- A note `notes/2026-12-27-research-slot-capacity-holders.md` gives, for each full interval in the named tails, the share held by each kind, with the commands that produced it, and a recommendation.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.65 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the figures, the recommendation, proposed follow-ups (I file them) and `## Review notes`. Send `[docket-nwi.65 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.65 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.65-capacity-holders. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
