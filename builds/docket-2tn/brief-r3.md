# Brief: docket-2tn

## This build
- Ticket: docket-2tn
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/counted on feat/docket-2tn-count-reviews
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): counted
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-2tn/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-2tn as the owner picked: Counted, so a research review waiting in Results counts in the project badge and the Decisions total (one open question plus one waiting review reads 2), returning to the question count after Accept; the Questions tab keeps its own count and the Results badge goes away once nothing waits.


## This round
The coordinator is now t5cg (t4d6 ended). Your build was gated at afc48271 but never published: the pull request body allowed 16 pictures and your 10 approved changes need 20. That limit is gone (docket-xg4.38, merged in #492). The tip has moved to `87e8c8a9b6f5daa20a41e661927cf232ca594e51` on `origin/feat/docket-dnc.37.3-split-desk`, which also merged the Review desk (#494: the right-hand decisions panel rebuilt). Main is the work branch again since today (#416) but does not yet contain 87e8c8a9, so keep merging the old branch for this round.

Do this now:

1. `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`. A trial merge here conflicts in `crates/docket-window/src/view/needs_you.rs`, the file the Review desk rebuilt. Resolve it keeping the tip's structure and your approved "Counted" look: waiting reviews counted in the project badge and the Decisions counts.
2. If the places your approved pictures show (the Results tab, the project badge, the Decisions tab count) no longer exist in that form on the Review desk, so the approved look cannot be kept as pictured, stop before the gate. Capture what your change looks like on the current desk as a proposal (before at 87e8c8a9, after at your merged head, under `.pi/design/docket-2tn/<change>/before.png` and `counted-on-desk.png`), send me `[docket-2tn images] <folder>` with one line per change saying what differs from the approved picture, and wait: docket takes that decision from pictures, not words.
3. If the approved look holds: rerun your tests, recapture all 10 approved change keys (before at 87e8c8a9, after at your merged head, same sizes, themes and made-up data, private headless Sway, never the owner's window), and update `~/dev/utils/docket/builds/docket-2tn/evidence/manifest.json` with one row per change key.
4. Final gate at the merged head from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-2tn --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once. If the gate runner refuses about a branch rather than running, send me the exact refusal and stop.
5. Report to the path in this brief with the new `Captured:` line (full base and head SHAs), a `Visual change:` line per change, differences from the approved pictures under their own heading, and `## Review notes`. Send `[docket-2tn report] PATH` to t5cg.

Siblings: docket-xg4.35 (pull request card, `pulls/view.rs`) is on its own fix round; docket-xg4.40 (machine tabs) is in review. Neither touches `needs_you.rs`.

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
