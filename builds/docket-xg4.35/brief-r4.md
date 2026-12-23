# Brief: docket-xg4.35

## This build
- Ticket: docket-xg4.35
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/prfitted on feat/docket-xg4.35-pr-card-fitted
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): prfitted
- Base: 3dc6286fabc6f51c23a8a45165990188bb841be5
- Report: ~/dev/utils/docket/builds/docket-xg4.35/report-r4.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-xg4.35 as the owner picked: Fitted, so each pull request card ends after its own content with no empty band under the action row; Copy number moves into the right side of the card header and still appears on hover or focus.


## This round
The owner picked "Fitted" from your pictures of the current window (docket-q-5e6800482e5fc443). Finish and gate it. Your head 83041524 already has `main` 55b1b39a merged.

1. If `origin/main` (cached ref) has moved past 55b1b39a, merge it first and rerun the pull request button tests and your five Fitted regressions.
2. Final evidence, native captures in private headless Sway, made-up data, never the owner's window: the two change keys the owner saw, `personal-1198-dark` and `personal-658-light`, Before at the `main` you merged and After at your final head, cropped to the cards only, no tab bar in frame. Compare each After with the picture he picked (`.pi/design/docket-xg4.35/<change>/fitted.png`) with `magick compare -metric AE` and report the differing-pixel counts; they should be 0. Write `~/dev/utils/docket/builds/docket-xg4.35/evidence/manifest.json`: one row per change key (`change` as `docket-xg4.35/personal-1198-dark` and `docket-xg4.35/personal-658-light`, `before`, `after`), plain distinct file names in that folder.
3. The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Final gate once, from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.35 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. A timeout spent entirely in the gate queue is not a failure: rerun. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
4. Report to the path in this brief with a `Captured: <base full sha> <head full sha>` line, a `Visual change:` line per change key, anything that differs from the picked pictures under its own heading, and `## Review notes`. Send `[docket-xg4.35 report] PATH` to t5cg. Don't push.

Running siblings: docket-xg4.46 (Pull requests pictures list, also in `crates/docket-window/src/pulls/`), docket-nwi.30 (slot ranks).


## Read first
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
docket-xg4.35 docket-q-5e6800482e5fc443 bad9f163620ca9d70d5bbab1e179f6f62b8157845236f94782c9b98127f34fa2 Fitted

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.35 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xg4.35 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.35 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/prfitted. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
