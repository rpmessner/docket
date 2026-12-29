# Brief: docket-xg4.39

## This build
- Ticket: docket-xg4.39
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-xg4.39-offline-icon-build on fix/docket-xg4.39-offline-icon
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.39-offline-icon-build
- Base: be9deae9899fab3ef73b23dd4bbf610a43538ae1
- Report: ~/dev/utils/docket/builds/docket-xg4.39/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build the owner's pick **Leading** (docket-q-02f84e99efff88bc) for docket-xg4.39 (`docket show docket-xg4.39`). An offline machine's tab replaces its server icon with a slashed server, so the tab is no wider than a reachable one, and 'Unreachable' moves into a hover tooltip.


## This round
Recapture only. Your accepted build is reviewed. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/docket-worktrees/docket-xg4.39-offline-icon-build merge --no-ff -m "chore(docket-xg4.39): merge main into fix/docket-xg4.39-offline-icon" origin/main`. Use exactly that title, because publish's review check rejects any other. If the merge conflicts, stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-xg4.39/evidence/manifest.json`, with the same made-up data, sizes, themes and crops as your accepted pictures and the same capture script. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-xg4.39/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-xg4.39 report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

## Read first
- `docket show docket-xg4.39` and the saved design question at `~/dev/utils/docket/builds/docket-xg4.39/design-question.json` (read only; don't run `docket question`): its ask and `design_options["Leading"]`.
- The picked pictures: download each `after` and `before` from that option's URLs on `pr-assets`. Change keys: `one-dark-1198`, `one-light-658`, `several-dark-1198`, `several-light-658`, `tooltip-dark-1198`, `tooltip-light-658`.
- The design round's report `~/dev/utils/docket/builds/docket-xg4.39/report*.md` and its mockup scaffolding on branch `archive/design/docket-xg4.39-offline-icon` (read only; don't merge it).


## Tickets
docket-xg4.39

## Skills
- `tdd`: a rendered window test that fails on today's layout and pins the picked behaviour.
- `verify-before-claiming` before the report.


## Decisions already made
- Leading: the slashed server replaces the server icon; no trailing icon, no visible word.
- The accessible label stays '{name} Unreachable'. The tab strip doesn't overflow at 240 px.
- Captures: made-up data only, never the owner's window or name, cropped to the part that changed, no tab bar in frame.


## Scope and boundaries
In: an offline machine tab's icon and its hover tooltip.
Out: reachable tabs, how reachability is decided, the accessible label.
Running siblings: the after-pick builds of docket-xg4.39 (machine tabs), docket-gi0 (Graph factory view) and docket-xg4.43 (Board cards), all in `crates/docket-window`; merge main and keep both sides if one lands first. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
docket-xg4.39 docket-q-02f84e99efff88bc b0cb207a69b8a63f0b91ea488258ad4c2753c673e9512d90047b968d18d17715 Leading

## Done when
- The tests above fail before the change and pass after.
- Final evidence: native captures in private headless Sway with made-up data. For each change key, Before is at the `main` you branched from and After is at your final head, at the same crops as the picked pictures. Compare each After with the picked picture using `magick compare -metric AE`, and explain any differing pixels under their own heading. Write `~/dev/utils/docket/builds/docket-xg4.39/evidence/manifest.json` with one row per change key (`change` as `docket-xg4.39/<key>`, `before`, `after`), using plain distinct file names in that folder.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.39 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. A timeout spent entirely in the gate queue is not a failure: rerun it.
- Report with a `Captured: <base full sha> <head full sha>` line, a `Visual change:` line per change key, and `## Review notes`. Send `[docket-xg4.39 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.39 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-xg4.39-offline-icon-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
