# Brief: docket-e7x.9

## This build
- Ticket: docket-e7x.9
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-e7x.9-running-sha on fix/docket-e7x.9-running-sha
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-e7x.9-running-sha
- Base: 12579cc532342c47ba0bf1d88511fe48c7b8ae18
- Report: ~/dev/utils/docket/builds/docket-e7x.9/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Fix docket-e7x.9: a machine that has never activated a managed build reports the desktop's revision as its own in its updater check-in. Ticket: `docket show docket-e7x.9`.


## Read first
- `AGENTS.md`; `docket show docket-e7x.9`.
- `scripts/updater_schedule.py` `_report_checkin` (line ~516: `running_sha = active.revision if active is not None else candidate.revision`), `scripts/updater_checkins.py`, and where docket reads check-ins (`docket updater check-ins --json` and the window's machine strip).
- `scripts/test_checkins.py`.


## Tickets
docket-e7x.9

## Skills
- `tdd`: with no active build, the check-in's running revision is not the candidate's (unknown, or the installed CLI's own revision); with an active build it is that build's. Show it failing first. Then the reader: an unknown running revision doesn't read as "Still on <target>".
- `verify-before-claiming`.


## Decisions already made
- Older desktops must still read the new check-in: make the field optional or nullable rather than renaming it.


## Scope and boundaries
In: the check-in's running revision, its reader's text, tests. Out: builds and enrollment.
Running siblings: docket-e7x.10 also edits `scripts/updater_schedule.py` (cargo resolution); keep edits there minimal and say which lines you touched. Also docket-nwi.55 (slots) and design rounds docket-1ph.16, docket-1ph.17, docket-xg4.49, docket-xg4.50.
Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- Small.
- The new tests fail before the fix and pass after.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.9 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report in the `pr` format with `## Review notes`. Send `[docket-e7x.9 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-e7x.9 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-e7x.9-running-sha. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
