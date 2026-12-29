# Brief: docket-xg4.43

## This build
- Ticket: docket-xg4.43
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-xg4.43-card-gap-build on fix/docket-xg4.43-card-gap
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.43-card-gap-build
- Base: be9deae9899fab3ef73b23dd4bbf610a43538ae1
- Report: ~/dev/utils/docket/builds/docket-xg4.43/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build the owner's pick **Beside marks** (docket-q-13770cf7b77d439d) for docket-xg4.43 (`docket show docket-xg4.43`). Board cards get no empty line between the ticket id and the title: the Copy button goes in the card's top row beside the status marks, instead of wrapping to a row of its own.


## This round
Recapture only. Your accepted build is reviewed. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/docket-worktrees/docket-xg4.43-card-gap-build merge --no-ff -m "chore(docket-xg4.43): merge main into fix/docket-xg4.43-card-gap" origin/main`. Use exactly that title, because publish's review check rejects any other. If the merge conflicts, stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-xg4.43/evidence/manifest.json`, with the same made-up data, sizes, themes and crops as your accepted pictures and the same capture script. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-xg4.43/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-xg4.43 report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

## Read first
- `docket show docket-xg4.43` and the saved design question at `~/dev/utils/docket/builds/docket-xg4.43/design-question.json` (read only; don't run `docket question`): its ask and `design_options["Beside marks"]`.
- The picked pictures: download each `after` and `before` from that option's URLs on `pr-assets`. Change keys: `board-658-light`, `copy-revealed-658-light`, `board-1198-dark`.
- The design round's report `~/dev/utils/docket/builds/docket-xg4.43/report*.md` and its mockup scaffolding on branch `archive/design/docket-xg4.43-card-gap` (read only; don't merge it).


## Tickets
docket-xg4.43

## Skills
- `tdd`: a rendered window test that fails on today's layout and pins the picked behaviour.
- `verify-before-claiming` before the report.


## Decisions already made
- Beside marks: Copy sits in the top row next to the status marks, hidden at rest and shown on hover as today.
- The cause is known: `Theme::card_number` adds `number::beside_number` as a separate child, which wraps to its own row on narrow cards.
- In the picked pictures atlas-1.8's id sits about 13 px lower than its neighbours' at rest. The owner picked this knowing it; match the picture rather than levelling it.
- Captures: made-up data only, never the owner's window or name, cropped to the part that changed, no tab bar in frame.


## Scope and boundaries
In: where the Board card's Copy button sits.
Out: what a card says, its marks and lanes, the 1198 px layout.
Running siblings: the after-pick builds of docket-xg4.39 (machine tabs), docket-gi0 (Graph factory view) and docket-xg4.43 (Board cards), all in `crates/docket-window`; merge main and keep both sides if one lands first. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
docket-xg4.43 docket-q-13770cf7b77d439d 09e93f273c968fa7f5bfbd1a276e37ad645b359807291ba1eff480d7c393ed5e Beside marks

## Done when
- The tests above fail before the change and pass after.
- Final evidence: native captures in private headless Sway with made-up data. For each change key, Before is at the `main` you branched from and After is at your final head, at the same crops as the picked pictures. Compare each After with the picked picture using `magick compare -metric AE`, and explain any differing pixels under their own heading. Write `~/dev/utils/docket/builds/docket-xg4.43/evidence/manifest.json` with one row per change key (`change` as `docket-xg4.43/<key>`, `before`, `after`), using plain distinct file names in that folder.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.43 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. A timeout spent entirely in the gate queue is not a failure: rerun it.
- Report with a `Captured: <base full sha> <head full sha>` line, a `Visual change:` line per change key, and `## Review notes`. Send `[docket-xg4.43 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.43 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-xg4.43-card-gap-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
