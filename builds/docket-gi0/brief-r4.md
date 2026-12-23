# Brief: docket-gi0

## This build
- Ticket: docket-gi0
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-gi0-factory-view-build on fix/docket-gi0-factory-view
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-gi0-factory-view-build
- Base: be9deae9899fab3ef73b23dd4bbf610a43538ae1
- Report: ~/dev/utils/docket/builds/docket-gi0/report-r4.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build the owner's pick **Flow map** (docket-q-4681e37a19ca16d5) for docket-gi0 (`docket show docket-gi0`). A factory view in Graph: stage boxes joined by arrows, each live build's ticket ID inside the box of the stage its log records, across projects, the other allowed routes listed underneath, and the owner's gates (Go, Design pick, Approve PR) marked with a diamond. This is Medium: a new Graph mode.


## This round
Recapture only. Your accepted build is reviewed. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/docket-worktrees/docket-gi0-factory-view-build merge --no-ff -m "chore(docket-gi0): merge main into fix/docket-gi0-factory-view" origin/main`. Use exactly that title, because publish's review check rejects any other. If the merge conflicts, stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-gi0/evidence/manifest.json`, with the same made-up data, sizes, themes and crops as your accepted pictures and the same capture script. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-gi0/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-gi0 report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

## Read first
- `docket show docket-gi0` and the saved design question at `~/dev/utils/docket/builds/docket-gi0/design-question.json` (read only; don't run `docket question`): its ask and `design_options["Flow map"]`.
- The picked pictures: download each `after` and `before` from that option's URLs on `pr-assets`. Change keys: `graph-1198-dark`, `graph-658-light`.
- The design round's report `~/dev/utils/docket/builds/docket-gi0/report*.md` and its mockup scaffolding on branch `archive/design/docket-gi0-factory-view` (read only; don't merge it).


## Tickets
docket-gi0

## Skills
- `tdd`: a rendered window test that fails on today's layout and pins the picked behaviour.
- `verify-before-claiming` before the report.


## Decisions already made
- Flow map, not Stage board (the owner picked it over the coordinator's recommendation): boxes and arrows, IDs inside boxes, extra routes listed underneath, gates as diamonds.
- Every running build appears once, in the stage its loop's last stage line records; an off-graph move is shown; a project not on the factory shows its builds as Unstaged, never hidden.
- A stage move shows without restarting the window.
- Read the factory definition from the skills repo's `factory/factory.yaml`; don't change it or how stages are recorded.
- Run `ux-critique` on your After captures and fix what it finds before the report.
- Captures: made-up data only, never the owner's window or name, cropped to the part that changed, no tab bar in frame.


## Scope and boundaries
In: a new Graph mode and the window's reading of the factory definition and of build stage logs.
Out: the ticket graph and epic map, the factory definition, how stages are recorded.
Running siblings: the after-pick builds of docket-xg4.39 (machine tabs), docket-gi0 (Graph factory view) and docket-xg4.43 (Board cards), all in `crates/docket-window`; merge main and keep both sides if one lands first. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
docket-gi0 docket-q-4681e37a19ca16d5 0336b31d67bc70967f2e967642f3337b24ee71a28fb526df508ecc666b5f73b9 Flow map

## Done when
- The tests above fail before the change and pass after.
- Final evidence: native captures in private headless Sway with made-up data. For each change key, Before is at the `main` you branched from and After is at your final head, at the same crops as the picked pictures. Compare each After with the picked picture using `magick compare -metric AE`, and explain any differing pixels under their own heading. Write `~/dev/utils/docket/builds/docket-gi0/evidence/manifest.json` with one row per change key (`change` as `docket-gi0/<key>`, `before`, `after`), using plain distinct file names in that folder.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-gi0 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. A timeout spent entirely in the gate queue is not a failure: rerun it.
- Report with a `Captured: <base full sha> <head full sha>` line, a `Visual change:` line per change key, and `## Review notes`. Send `[docket-gi0 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-gi0 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-gi0-factory-view-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
