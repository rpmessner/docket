# Brief: docket-xg4.35

## This build
- Ticket: docket-xg4.35
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/prfitted on feat/docket-xg4.35-pr-card-fitted
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): prfitted
- Base: 3dc6286fabc6f51c23a8a45165990188bb841be5
- Report: ~/dev/utils/docket/builds/docket-xg4.35/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-xg4.35 as the owner picked: Fitted, so each pull request card ends after its own content with no empty band under the action row; Copy number moves into the right side of the card header and still appears on hover or focus.


## This round
The coordinator is now t5cg (t4d6 ended). Your build was gated at 270aa62a but never published: the pull request body allowed 16 pictures and your 10 approved changes need 20. That limit is gone (docket-xg4.38, merged in #492). Since then the integration tip moved to `87e8c8a9b6f5daa20a41e661927cf232ca594e51`, which also merged the Review desk (#494, the right-hand decisions panel rebuilt) and the Change list (#492).

Do this now:

1. `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`. It conflicts in `crates/docket-window/src/pulls/view.rs` (a trial merge here showed that one conflict; `input_tests/pull_buttons.rs` merges cleanly). Resolve it keeping the tip's structure and your approved Fitted spacing: 12 px below the blocker note and 12 px above the header, no empty band under the action row. If the pull request card now lives inside the Review desk and your change no longer applies as written, or the approved look can't be kept without changing the desk, stop and tell me with hc send before going further.
2. Rerun your 5 Fitted tests and the pull request button tests at the merged head.
3. Recapture all 10 approved change keys: before at `87e8c8a9` (the tip, without your change) and after at your merged head, same sizes and themes as before (658 and 1198, light and dark, the two hover states), made-up data, private headless Sway. Never the owner's window.
4. Write `~/dev/utils/docket/builds/docket-xg4.35/evidence/manifest.json`: one row per change key with `change`, `before`, `after` file names in that evidence folder, the shape used in `builds/docket-xg4.40/evidence/manifest.json`. Close-out pushes the pictures and writes the Change table itself.
5. Final gate at the merged head from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.35 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
6. Report to the path in this brief with the new `Captured:` line (full base and head SHAs), a `Visual change:` line, anything that now differs from the approved pictures under its own heading, and `## Review notes`. Send `[docket-xg4.35 report] PATH` to t5cg.

A sibling build, docket-xg4.40 (machine tabs only), is in review; it does not touch your files.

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
docket-xg4.35 docket-q-681db17f21d1a7b4 d2200fc7cf1f507bed090d5e0a871a330008810722f1fe53be37cb2b512f6e7f Fitted

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.35 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xg4.35 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.35 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/prfitted. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
