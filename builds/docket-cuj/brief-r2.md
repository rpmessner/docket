# Brief: docket-cuj

## This build
- Ticket: docket-cuj
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-cuj-menu-arrows on fix/docket-cuj-menu-arrows
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-cuj-menu-arrows
- Base: 951833cb86e0ddf191b62247a938570a019fd1c2
- Report: ~/dev/utils/docket/builds/docket-cuj/report-r2.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
The menu that "Projects · N running" opens always has its place numbers, order arrows and type button, in saved order (the owner's pick, option A). A hidden running project sits at its saved place with its "N running" label, and the menu is wide enough that the running project's name stays readable.


## Read first
- `AGENTS.md`; `docket show docket-cuj` (its checklist is the acceptance list) and `docket show docket-ism` in `~/dev/utils/docket`.
- The picked mockups (same pin): `https://github.com/rpmessner/docket/blob/8ad336caff2a3d611cb2c37986f3d80ee32fd0cc/docket-cuj/menu-1198/a-menu-1198.png?raw=true` and `.../docket-cuj/menu-658/a-menu-658.png?raw=true`; today: `.../menu-1198/before-menu-1198.png?raw=true`, `.../menu-658/before-menu-658.png?raw=true`.
- The cause: `project_menu` in `crates/docket-window/src/view/picker.rs` shows arrows and the type button only when `menu.first` is empty, and `open_running_picker` fills `first` with hidden running projects (#600). The prototype that made the mockups is on local branch `archive/design/docket-cuj-menu-arrows` (commit 4c351612): read it for the widening, don't merge it.
- `crates/docket-window/src/input_tests/topbar/running_hidden.rs`.


## Tickets
docket-cuj

## Skills
- `tdd` with the window's simulated-input tests: the menu opened from "Projects · N running" with a hidden running project shows place numbers, arrows and type button for every project that isn't parked, in saved order; moving one up changes its number; the running project's name is not cut to a few letters at 1198 and 658.
- The footer's running count keeps its approved behaviour (the same list); test it.
- The "+N more need you" list keeps its shorter form.
- `verify-before-claiming`; `ux-critique` on the captures.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Option A: saved order, no reordering of running projects. Widen the menu as in the mockup.
- Leave alone: the count on the Projects button, the "N running" labels, the "+N more need you" list, how order decides which builds start first.
- One row per project: running label, place number, arrows, type, Park and Pin, in narrow and wide windows.


## Scope and boundaries
In: `crates/docket-window/src/view/picker.rs`, its tests.
Out: the top bar's button, the slot ranker, other screens.
Running siblings: docket-yxv (Graph lines), docket-n0r.2 (settings CLI), docket-s24.1/.2/.3 (window GitHub reads). No shared files expected.
Capture in a private headless Sway with made-up data, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
docket-cuj docket-q-b5f8a62a5c493610 e6a802ab94a6e9fba483bf4076d97185d85017facf06183c6d88066c5834046b A: saved order (mockup)


## Done when
- The tests above pass.
- Captures before (cached `origin/main` build) and after, same size, theme and data, for changes `docket-cuj/menu-1198` (1198 dark) and `docket-cuj/menu-658` (658 light). Every PNG basename is unique across all changes and extras (for example `before-menu-1198.png`, `after-menu-1198.png`). Write `builds/docket-cuj/evidence/manifest.json` with both changes. Crop tightly to the menu.
- Final gates, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-cuj --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the fix, test names, captures list and `## Review notes`. Send `[docket-cuj report] PATH` to the coordinator. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-cuj --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-cuj-menu-arrows. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
