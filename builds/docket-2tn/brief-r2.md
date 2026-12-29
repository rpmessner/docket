# Brief: docket-2tn

## This build
- Ticket: docket-2tn
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/counted on feat/docket-2tn-count-reviews
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): counted
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-2tn/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-2tn as the owner picked: Counted, so a research review waiting in Results counts in the project badge and the Decisions total (one open question plus one waiting review reads 2), returning to the question count after Accept; the Questions tab keeps its own count and the Results badge goes away once nothing waits.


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
docket-2tn docket-q-940d47107e91a3bd 99263fc67e88563be16b053b6ffcbbe50d38180e1341b226e70359131e69d657 Counted


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-2tn --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-2tn report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-2tn --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/counted. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
