# Brief: docket-e7x.10

## This build
- Ticket: docket-e7x.10
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-e7x.10-asdf-cargo on fix/docket-e7x.10-asdf-cargo
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-e7x.10-asdf-cargo
- Base: 12579cc532342c47ba0bf1d88511fe48c7b8ae18
- Report: ~/dev/utils/docket/builds/docket-e7x.10/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Fix docket-e7x.10: on a Mac whose Rust comes from asdf, the updater records asdf's `cargo` shim, and under launchd the shim can't find `asdf`, so every scheduled build exits 127. Also: enroll accepts the pinned desktop's name in another case ("Desktop" for "desktop"). Ticket: `docket show docket-e7x.10`.


## Read first
- `AGENTS.md`; `docket show docket-e7x.10` (its body has the logged error and the candidate fixes).
- `scripts/enrollment.py` (where `shutil.which('cargo')` is recorded and where the alias is checked against the pinned desktop), `scripts/updater.py` `build`, and `scripts/updater_schedule.py`.
- The tests in `scripts/test_enrollment.py` and `scripts/test_consumer_install.py`.


## Tickets
docket-e7x.10

## Skills
- `tdd`: a test where `which('cargo')` returns an asdf shim path records (or resolves at build time) the real toolchain cargo, or builds with the PATH the shim needs; show it failing first. A test that enroll refuses an alias equal to the pinned desktop's name in any case.
- `verify-before-claiming`.


## Decisions already made
- Change nothing on work_mac; tests use fixtures only.
- Resolve the real cargo without running interactive shells or editing the owner's shell files.


## Scope and boundaries
In: the updater's cargo resolution, the alias check, their tests. Out: the check-in's running revision (that's docket-e7x.9, a running sibling in `scripts/updater_schedule.py`: keep your edits there minimal and say which lines you touched).
Running siblings: docket-nwi.55 (slots), docket-e7x.9, docket-1ph.16, docket-1ph.17, docket-xg4.49, docket-xg4.50 (design rounds).
`git fetch` can fail from builds; use cached `origin/main`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Small.
- The new tests fail before the fix and pass after.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.10 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report in the `pr` format with `## Review notes`. Send `[docket-e7x.10 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-e7x.10 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-e7x.10-asdf-cargo. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
