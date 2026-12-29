# Brief: docket-xg4.45

## This build
- Ticket: docket-xg4.45
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-xg4.45-range-label-build on fix/docket-xg4.45-range-label
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.45-range-label-build
- Base: ee315abde84c1a911913ab500533006d19424a64
- Report: ~/dev/utils/docket/builds/docket-xg4.45/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build the owner's pick **Any of its content shows** (docket-q-e6c51969b9e53bab) for the range label under the pull request Pictures list. A row counts in "Showing A–B of N" when any of its content is visible, and padding alone never counts. Scrolled to the end it reads "Showing 8–10 of 10" (not 7–10), and with rows 4 and 7 half visible it reads "Showing 4–7". The wording stays exactly as it is. Ticket: docket-xg4.45 (`docket show docket-xg4.45`).


## This round
Recapture only. Your accepted build is reviewed. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/docket-worktrees/docket-xg4.45-range-label-build merge --no-ff -m "chore(docket-xg4.45): merge main into fix/docket-xg4.45-range-label" origin/main`. Use exactly that title, because publish's review check rejects any other. If the merge conflicts, stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-xg4.45/evidence/manifest.json`, with the same made-up data, sizes, themes and crops as your accepted pictures and the same capture script. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-xg4.45/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-xg4.45 report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

## Read first
- `docket show docket-xg4.45` and `docket question show docket-q-e6c51969b9e53bab --json` (the ask and `design_options["Any of its content shows"]`).
- The picked pictures: download each `after` and `before` from that option's URLs on `pr-assets`. Change keys: `end-658-light`, `middle-658-light`, `end-1198-dark`, `middle-1198-dark`.
- The Pictures list and its range label in `crates/docket-window/src/pulls/`, plus its existing tests.
- The design round's mockup scaffolding is archived on branch `archive/proto/docket-xg4.45-range-label`. Read it only, and don't merge it.


## Tickets
docket-xg4.45

## Skills
- `tdd`: a window test that fails today at the end of a 10-row list (7–10, expected 8–10), and one for the half-scrolled middle case (4–7). A test pins that a padding-only intersection doesn't count (from the ticket's How to check).
- `verify-before-claiming` before the report.


## Decisions already made
- Any visible content counts; padding alone never counts. The wording doesn't change.
- Captures: made-up data, never the owner's window, cropped to the list and its label, no tab bar in frame.


## Scope and boundaries
In: how the range label computes its first and last rows.
Out: the label's wording, the list layout, the Change list elsewhere.
Running siblings: docket-xg4.35 (pull request cards, also in `crates/docket-window/src/pulls/`, publishing soon: if your branch conflicts with it after it merges, merge main and keep both). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
docket-xg4.45 docket-q-e6c51969b9e53bab fda12e21b80265e741e5bef836e93067a910d5784f5f840a6b2236811d98d7fe Any of its content shows

## Done when
- The tests above fail before the change and pass after.
- Final evidence: native captures in private headless Sway, made-up data. For each of the four change keys, Before is at the `main` you branched from and After is at your final head, at the same crops as the picked pictures. Compare each After with the picked picture using `magick compare -metric AE`, and explain any differing pixels under their own heading. Write `~/dev/utils/docket/builds/docket-xg4.45/evidence/manifest.json` with one row per change key (`change` as `docket-xg4.45/<key>`, `before`, `after`), using plain distinct file names in that folder.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.45 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. A timeout spent entirely in the gate queue is not a failure: rerun it.
- Report with a `Captured: <base full sha> <head full sha>` line, a `Visual change:` line per change key, and `## Review notes`. Send `[docket-xg4.45 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.45 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-xg4.45-range-label-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
