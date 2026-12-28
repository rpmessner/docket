# Brief: docket-nwi.66

## This build
- Ticket: docket-nwi.66
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.66-grant-lapses on research/docket-nwi.66-grant-lapses
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.66-grant-lapses
- Base: 3b2a074c235abd938ca3ba306c6e18086bc645a3
- Report: ~/dev/utils/docket/builds/docket-nwi.66/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-nwi.66: find why 22 build-slot grants lapsed unused in the first live week. For each, trace when the grant was issued, whether and when its notice reached the coordinator, and why it wasn't redeemed by its deadline. Recommend fixes only where the trace supports them.


## Read first
- `AGENTS.md`; `docket show docket-nwi.66` and `docket show docket-nwi` in `~/dev/utils/docket`.
- docket-nwi.63's note `notes/2026-12-27-research-slot-wait-tails.md` and report `builds/docket-nwi.63/report.md`. If the note isn't on main yet, read it from the nwi.63 worktree under `~/dev/utils/docket-worktrees/` (branch `research/docket-nwi.63-wait-tails`).
- Spec `docs/specs/build-slots.md` (grant deadlines, lapse pauses); the slot history and grant code in docket-core (read-only).
- Coordinators' logs where they exist: `builds/*/loop.md` in each repo's main checkout (read-only). Herdr messages aren't kept, so say where delivery can't be proven.


## Tickets
docket-nwi.66

## Skills
- Analysis: no code changes. If you find a bug, describe it with evidence and stop.
- `diagnosing-bugs` for method; `verify-before-claiming` for every figure.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Read-only, on a snapshot copy under `/var/tmp`. Change no slot records, grants, holds or limits.
- Same week and snapshot as docket-nwi.22 and docket-nwi.63.
- Group the lapses by cause (for example: notice not seen, ticket held or moved to Backlog after the grant, launch refused, coordinator busy). Known cases from today: grants issued just before a ticket moved to Backlog. Count them, but don't let them hide other causes.
- No machine names, work-project names or paths in the note.


## Scope and boundaries
- Stay in this worktree and branch; never push. Temp files under `/var/tmp`. Create new files with the write tool, then change them with the edit tool.
- Running siblings: docket-nwi.65 (what holds full capacity, the same history: read-only too, so no clash), docket-nwi.64, docket-boo.2, docket-boo.3, docket-n0r.16, docket-n0r.8.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- A note `notes/2026-12-27-research-slot-grant-lapses.md` accounts for all 22 lapses by cause, with evidence and the commands that produced it, and recommendations.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.66 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the causes, recommendations, proposed follow-ups (I file them) and `## Review notes`. Send `[docket-nwi.66 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.66 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.66-grant-lapses. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
