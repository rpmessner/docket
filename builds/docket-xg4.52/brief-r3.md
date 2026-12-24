# Brief: docket-xg4.52

## This build
- Ticket: docket-xg4.52
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-xg4.52-short-limit on fix/docket-xg4.52-short-limit
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.52-short-limit
- Base: 2191c49974a0d1277c522e46c9466e48ee88a238
- Report: ~/dev/utils/docket/builds/docket-xg4.52/report-r3.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Build docket-xg4.52 as the owner picked ("Short wording 860-914 px (mockup)", docket-q-709e0580e2380f66): between 860 px and the width where the full all-projects row fits (about 915 px), the footer uses the short wording ("7 running", "Limit: 10") with 8 px gaps between "7 running", the Limit button, the divider and the repo share; the tooltip keeps "Limit for all projects: 10". Below 860 px and at full width nothing changes. No control is clipped anywhere from 600 to 1198 px.


## This round
The code, tests and wider range are good. The pictures need redoing, as the brief asked:

1. Merge cached `origin/main` (it must contain "Merge pull request #580"; if not, tell me).
2. Recapture all five changes (width-860-dark, width-900-dark, width-914-light, width-960-dark, width-1198-dark) with the real `docket ui` in a private headless Sway (own XDG dirs, made-up data), not the offscreen test renderer. Before = a separate build of that merged `origin/main` commit, not your head with the constant set to 0; after = your final head. Same tight footer crops.
3. Update the manifest (list of rows) and `Captured: <main sha> <head sha>` (full SHAs) in the report.
4. Rerun the final gate once, then send `[docket-xg4.52 report] PATH`.

No other code changes.

## Read first
- `AGENTS.md`; `docket show docket-xg4.52`; `builds/docket-xg4.52/report.md` (the sweep, the mockup and how it was built). The prototype branch is archived as `archive/design/docket-xg4.52-limit-clip`: port the working logic, leave the throwaway parts.
- The all-projects footer in `crates/docket-window/src/view.rs` (`footer`) and the limit control.


## Tickets
docket-xg4.52

## Skills
- `tdd`: a render test sweeping 600-1198 px (20 px steps, plus 1 px steps 840-930) asserting every all-projects footer control's right edge is inside the footer; at 900 px the label is "Limit: 10" with the full wording in the tooltip; at 1198 px it is unchanged.
- `ux-critique` on the pictures; `verify-before-claiming`.


## Decisions already made
- Match the picked mockup at 0533d5b7 (pinned pictures in the question), including the 8 px gaps in that range only.


## Scope and boundaries
In: the all-projects footer's width rule, gaps and tests. Out: the epic coordinator button (docket-xg4.51, building now in the same footer code; keep edits small and say which shared lines you touched).
Running siblings: docket-xg4.51 (footer), docket-nwi.57 (publishing; slots). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`.


## Browser checks
None.


## Design
docket-xg4.52 docket-q-709e0580e2380f66 465ebbc2a54895af9b7f990d169985ced6c00cd61311fe37f64b766e7cb411b5 Short wording 860-914 px (mockup)

## Done when
- Render tests above pass.
- Pictures for each picked change (width-860-dark, width-900-dark, width-914-light, width-1198-dark): before = cached `origin/main`, after = your head, same made-up data, private headless Sway, tight crops. Write `builds/docket-xg4.52/evidence/manifest.json` as a list of `{"change":"docket-xg4.52/<name>","before":abs,"after":abs}` and put `Captured: <base> <head>` (full SHAs) in the report.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.52 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report in the `pr` format with `## Review notes`; no owner names. Send `[docket-xg4.52 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.52 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-xg4.52-short-limit. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
