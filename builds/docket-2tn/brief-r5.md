# Brief: docket-2tn

## This build
- Ticket: docket-2tn
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/counted on feat/docket-2tn-count-reviews
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): counted
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-2tn/report-r5.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-2tn as the owner picked: Counted, so a research review waiting in Results counts in the project badge and the Decisions total (one open question plus one waiting review reads 2), returning to the question count after Accept; the Questions tab keeps its own count and the Results badge goes away once nothing waits.


## This round
Recapture only. Your accepted build is reviewed. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/counted merge --no-ff -m "chore(docket-2tn): merge main into feat/docket-2tn-count-reviews" origin/main`. Use exactly that title, because publish's review check rejects any other. If the merge conflicts, stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-2tn/evidence/manifest.json`, with the same made-up data, sizes, themes and crops as your accepted pictures and the same capture script. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-2tn/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-2tn report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

## Read first
- `AGENTS.md`; `docket show docket-2tn` and `builds/docket-2tn/report.md` (the Counted pictures and where to look at each width) in `~/dev/utils/docket`. Approved pictures: `~/dev/utils/docket-assets/docket-2tn/`.


## Tickets
docket-2tn

## Skills
- `tdd`: a test that fails on the tip with the badge and Decisions total at 1 while a review waits; then rendered window tests for the pictured states.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner picked Counted on docket-q-940d47107e91a3bd. Build only what's pictured; anything else stays as it is and goes in report.md's open list.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask.
- The question has 10 approved changes, which is 20 pictures; docket's PR body allows 16 until docket-xg4.38 lands. Capture all 10 pairs anyway; publishing waits on xg4.38, not you.
- For the PR, write builds/docket-2tn/evidence/manifest.json (change, before, after per approved change key), and capture before on the integration tip you last merged, after on your head, into builds/docket-2tn/evidence/compare/<key>/{before,after}.png, with 'Captured: <tip sha> <head sha>' in report.md.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-2tn docket-q-212feb14d3832d0a 2ad41063fa89d21dc7f4427980bd053289f90f131e75a9ce8bb2931e7c8c3f9d Counted

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-2tn --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-2tn report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-2tn --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/counted. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
