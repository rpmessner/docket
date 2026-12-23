# Brief: docket-p9m.25

## This build
- Ticket: docket-p9m.25
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-p9m.25-main-red on fix/docket-p9m.25-main-red
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.25-main-red
- Base: 7a422b75ccd0770afece2a6110f3cbfde73ea1b8
- Report: ~/dev/utils/docket/builds/docket-p9m.25/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Main's gate passes again. Two window tests fail on unchanged main 7a422b75 after several pull-card and send-back changes merged together. Find which merge broke each one, and fix it so every merged change keeps its intent. Ticket: docket-p9m.25 (`docket show docket-p9m.25`).


## Read first
- `docket show docket-p9m.25`: the two failures and the suspect merges.
- `builds/docket-e7x.7/gate-fail-1.log` in the main checkout: the full failure output.
- The merged tickets' change documents: `builds/docket-xg4.35/`, `builds/docket-p9m.23/`, `builds/docket-jh1/`, `builds/docket-xg4.43/` (pr.md and the last report in each).
- `docs/coordinator.md` is the coordinator's; don't edit it.


## Tickets
docket-p9m.25

## Skills
- `diagnosing-bugs`: reproduce each failure on main first with its exact test name, then `git bisect` over main's merge commits to name the merge that broke it.
- The two failing tests are the red tests. Don't weaken them: change a test only where two merged expectations truly disagree, and say which change wins and why.
- `verify-before-claiming` before the report.


## Decisions already made
- Keep every merged change's behaviour: fitted cards (xg4.35), send-back on a stale card (p9m.23), send-back contact (jh1), card gap (xg4.43).
- If the right fix changes what a card shows (not just a test), stop and send t5cg a picture of the before and after first. Visual changes need the owner's pick.


## Scope and boundaries
In: `crates/docket-window/src/pulls/`, `crates/docket-window/src/input_tests/pull_buttons*`, `crates/docket-window/src/input_tests/wake*`.
Out: docket-core send-back records, other panes.
Running siblings: nwi.15 (slots, docket-core), e7x.7 (Mac scripts), c9s.9 (design round, Board/Graph). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Both tests fail on main and pass after the fix: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-window --lib -- input_tests::pull_buttons::fitted::pull_card_ends_one_padding_below_its_content input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits`.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.25 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the bisect result for each failure, the fix, and `## Review notes`. Send `[docket-p9m.25 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.25 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-p9m.25-main-red. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
