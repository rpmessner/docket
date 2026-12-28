# Brief: docket-nwi.69

## This build
- Ticket: docket-nwi.69
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.69-lock-flake on fix/docket-nwi.69-lock-flake
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.69-lock-flake
- Base: 02e88714d4faddf3f32f05234f6a55849075099d
- Report: ~/dev/utils/docket/builds/docket-nwi.69/report.md
- Test-session model: openai-codex/gpt-6.2-luna

## Goal
docket-nwi.69: the collision report test stops failing gates when Git removes a transient lock file between its two `.git/objects` snapshots.


## Read first
- `AGENTS.md`; `docket show docket-nwi.69` in `~/dev/utils/docket`.
- `scripts/test_collision_report.py`, around line 211 (`ReportTest.test_trial_uses_later_head_when_the_published_pull_moves_to_the_pilot_target`), and the fixture helper that snapshots `.git/objects`.
- The failure: `~/dev/utils/docket/builds/docket-n0r.16/gate-fail-1.log`.


## Tickets
docket-nwi.69

## Skills
- `tdd`: a lock file added or removed between snapshots doesn't fail the comparison, and a new real object still does. Both seen with the old helper first: the lock case fails and the object case passes.
- Prefer the root cause: if the fixture can turn off Git's background maintenance (for example `maintenance.auto=false` and `gc.auto=0` in the fixture repo), do that, and also ignore `*.lock` in the snapshot. Say which you did and why.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Test-only. The collision report code is unchanged.


## Scope and boundaries
- Stay in this worktree and branch; never push. Temp files under `/var/tmp`. Create new files with the write tool, then change them with the edit tool.
- Running siblings: docket-nwi.68, docket-nwi.67, docket-n0r.18, docket-euh.1. None touches this test, as far as I know.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The tests above pass and were seen failing first. The script test suite passes 5 times in a row: `for i in 1 2 3 4 5; do python3 -B -m unittest discover -s scripts -p 'test_*.py' || break; done`.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.69 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with `## Review notes`. Send `[docket-nwi.69 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.69 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.69-lock-flake. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
