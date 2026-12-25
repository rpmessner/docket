# Brief: docket-ism

## This build
- Ticket: docket-ism
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-ism-running-count on feat/docket-ism-running-count
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-ism-running-count
- Base: 1ddeb1aef53dee3229d2f3847e94a7e44c4fde18
- Report: ~/dev/utils/docket/builds/docket-ism/report-r3.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
When a project whose tab is hidden (dropped because the window is too narrow) has builds running, the Projects button says so: `Projects · N running`, where N counts running builds in hidden projects only. Opening it lists the hidden projects with running builds first, each row tagged `N running`. This is the owner's pick B from the design round.


## This round
Review of `0a83b4c7`: accepted except open item 1. Count it.

- The ticket's For you is "When a project with running builds has no visible tab, the window tells you so". An unranked project (more than five, not pinned, nothing waiting) that has running builds also has no visible tab, and today it gets no hint at all. That is the same symptom. Count its running builds in N, and put it in the running-first list with its `N running` tag, the same as a tab dropped for width.
- Add a red test for it: an unpinned project outside the ranked five, with running builds and nothing waiting, adds to `Projects · N running` and is listed first.
- Items 2 and 3 stay as they are.
- If this changes either picture, retake it at the final HEAD against current main. Keep `manifest.json`'s shape and update it.
- Rerun the same gate command at the new HEAD, update the report (as report-r3), and send `[docket-ism report] PATH`. Don't push.

## Read first
- `AGENTS.md`; `docket show docket-ism` in `~/dev/utils/docket`.
- The design round's report `~/dev/utils/docket/builds/docket-ism/report.md` (findings, the prototype at `179d5760` archived as branch `archive/design/docket-ism-hidden-tab`, which you may read but not merge) and its B pictures: `docket question show docket-q-6ca9251626e3d724`.
- `fit_tabs` in `crates/docket-window/src/view/picker/shortcuts.rs`, the Projects button and the project list. Per-project running counts: `Limits::capacity(prefix, …).repo_running`.


## Tickets
docket-ism

## Skills
- `tdd` at `fit_tabs` and the list ordering: red tests that a hidden project with running builds adds its count to the Projects button label and reserves room for it; that no running builds in hidden projects leaves the button as `Projects`; that the list puts hidden running projects first with `N running`.
- `ux-critique` on the final captures; `verify-before-claiming` before the report.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Pick B only: the count lives on the Projects button. No separate chip. `+N more need you` is unchanged. The footer's running count stays as it is (making it clickable was part of A, not picked).
- N counts running builds in hidden projects only, not the footer total.
- Leave alone: which projects are pinned and their order, the per-tab waiting counts, the slot limit and its menu.
- Match the B mockups' wording, spacing and the 658 px light wrapped bar.


## Scope and boundaries
In: `crates/docket-window/` (top bar, picker, their tests) and whatever read of per-project running counts the window needs.
Out: how docket decides a build is running (sibling docket-nwi.61 is changing that in `crates/docket-core/src/herdr.rs`; consume the existing count and don't edit that file), the skills repo.
Running sibling: docket-nwi.61. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
Capture in a private headless Sway or the offscreen renderer with made-up data, never the owner's real window.


## Browser checks
None.


## Design
docket-ism docket-q-6ca9251626e3d724 e267cb7deed2f985f07c2af8d8d06d712333fc159d1ed2db8ed9399d9c06b292 B: count on the Projects button (mockup)

## Done when
- The red tests above pass.
- Final pictures at the final HEAD against current main, same made-up data, tightly cropped, with distinct before and after names, saved in `~/dev/utils/docket/builds/docket-ism/evidence/`: changes `docket-ism/topbar-1087` (1087 dark) and `docket-ism/topbar-658-light` (658 light). Add one extra of the opened list with the hidden running project first. Write `evidence/manifest.json` as a list of `{"change","before","after","extra":[paths]}` with `extra` a flat list.
- Final gates, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-ism --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the red and green test names, the pictures, and `## Review notes`. Send `[docket-ism report] PATH` to the coordinator. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-ism --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-ism-running-count. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
