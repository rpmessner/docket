# Brief: docket-xg4.51

## This build
- Ticket: docket-xg4.51
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-xg4.51-epic-word on fix/docket-xg4.51-epic-word
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.51-epic-word
- Base: 2191c49974a0d1277c522e46c9466e48ee88a238
- Report: ~/dev/utils/docket/builds/docket-xg4.51/report-r2.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Build docket-xg4.51 as the owner picked ("Say epic when the name does not fit (mockup)", docket-q-6fe3e0429ef6df26): the footer's epic coordinator button shows "Focus epic coordinator" / "Start epic coordinator" wherever the epic title doesn't fit on one row, with the full title in the tooltip; where even that doesn't fit, the footer stacks and shows the full title. Never an ellipsis or doubled spaces.


## Read first
- `AGENTS.md`; `docket show docket-xg4.51`; `builds/docket-xg4.51/report.md` (the mockup and how it was built). The prototype branch is archived as `archive/design/docket-xg4.51-epic-label`: port the working logic, leave the throwaway parts.
- The footer coordinator button label in `crates/docket-window/src/view.rs` (`footer`/`local_footer`) and the narrow-window "epic" rule.


## Tickets
docket-xg4.51

## Skills
- `tdd`: a render test at 600, 620, 640, 658 and 660 px for Focus and Start with a long epic title: the label is the full title or "epic", never an ellipsis or double space; the tooltip holds the full title.
- `ux-critique` on the pictures; `verify-before-claiming`.


## Decisions already made
- Match the picked mockup at de0df0fd (pinned pictures in the question). Only the label rule changes.


## Scope and boundaries
In: the label rule and its tests. Out: other footer controls (docket-xg4.52 is in design for the all-projects Limit button).
Running siblings: docket-nwi.57 (publishing; slots). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`.


## Browser checks
None.


## Design
docket-xg4.51 docket-q-6fe3e0429ef6df26 4fc615b5b4e52dc98cca096fb7916fc7bca56a3bf65ba088b9d535f39b917685 Say epic when the name does not fit (mockup)


## Done when
- Render tests above pass.
- Pictures for each picked change (focus-600-dark, focus-620-dark, focus-658-light, start-620-dark, start-658-light): before = cached `origin/main`, after = your head, same made-up data, private headless Sway, tight crops. Write `builds/docket-xg4.51/evidence/manifest.json` as a list of `{"change":"docket-xg4.51/<name>","before":abs,"after":abs}` and put `Captured: <base> <head>` (full SHAs) in the report.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.51 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report in the `pr` format with `## Review notes`; no owner names. Send `[docket-xg4.51 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.51 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-xg4.51-epic-word. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
