# Brief: docket-xg4.35

## This build
- Ticket: docket-xg4.35
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/prfitted on feat/docket-xg4.35-pr-card-fitted
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): prfitted
- Base: 3dc6286fabc6f51c23a8a45165990188bb841be5
- Report: ~/dev/utils/docket/builds/docket-xg4.35/report-r7.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-xg4.35 as the owner picked: Fitted, so each pull request card ends after its own content with no empty band under the action row; Copy number moves into the right side of the card header and still appears on hover or focus.


## This round
Recapture only. Your accepted build is reviewed. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/prfitted merge --no-ff -m "chore(docket-xg4.35): merge main into feat/docket-xg4.35-pr-card-fitted" origin/main`. Use exactly that title, because publish's review check rejects any other. If the merge conflicts, stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-xg4.35/evidence/manifest.json`, with the same made-up data, sizes, themes and crops as your accepted pictures and the same capture script. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-xg4.35/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-xg4.35 report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Read first
- ~/dev/utils/docket/builds/docket-xg4.35/report-r6.md
- `AGENTS.md`; `docket show docket-xg4.35` and `builds/docket-xg4.35/report.md` (cause: the hidden Copy number control still takes layout space; the Fitted pictures at 658 and 1198) in `~/dev/utils/docket`. Approved pictures: `~/dev/utils/docket-assets/docket-xg4.35/`.


## Tickets
docket-xg4.35

## Skills
- `diagnosing-bugs`: confirm the cause in a rendered window test first; it must fail on the tip by measuring the band.
- `tdd`: pin each pictured state, including hover/focus showing Copy number without covering the title.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner picked Fitted on docket-q-681db17f21d1a7b4: keep 12 px padding; cards are not equal height.
- Copy number sits in the header's right side and appears on hover or focus, as pictured; keyboard focus must still reach it.
- For the PR, capture before/after pairs per approved change: before on the integration tip you last merged, after on your head, into builds/docket-xg4.35/evidence/compare/<change>/{before,after}.png, with 'Captured: <tip sha> <head sha>' in report.md.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-xg4.35 docket-q-a70c8b1920956c98 892e737a0eb8e014ddbe700c9d5ba16932680c08621a139de73963c1f6685069 Copy icon

## Done when
The steps under This round are done and the report is sent. No gate this round; publish runs it.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.35 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/prfitted. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
