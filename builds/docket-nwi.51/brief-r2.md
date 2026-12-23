# Brief: docket-nwi.51

## This build
- Ticket: docket-nwi.51
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.51-gate-time on perf/docket-nwi.51-gate-time
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.51-gate-time
- Base: 9da5efc5811d919e5dd25fa582dfe23b8ec46847
- Report: ~/dev/utils/docket/builds/docket-nwi.51/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Cut the wall-clock time a build spends on gate checks without weakening any check. First measure where the time goes: slot queue, per-step, and inside `cargo test --workspace`. Then cut the largest real cost, and give fix rounds a targeted check before the full gate. Ticket: docket-nwi.51 (read it in full: `docket show docket-nwi.51`).


## This round

Publishing failed at the gate after main was merged into this branch (merge commit c50a2af6, docs commit 5f70f8c2 on top). One script test fails:

```
FAIL: test_killed_waiters_stop_counting_toward_place (test_gate_slot.Command.test_killed_waiters_stop_counting_toward_place)
AssertionError: Regex didn't match: '^gate: slot 1 of 1 after \d+s wait\n$' not found in
'gate: slot 1 of 1 after 6s wait\ngate: total 6s (including slot wait)\n'
```

That test arrived from main with docket-nwi.38 (commit bcf9c860, "Admit gate slot waiters in arrival order"). It expects the slot-wait line to be the waiter's whole stderr. Your change adds the `gate: total …` line, so the two changes conflict.

Fix it in this branch and keep both behaviours. Keep the total line you added, and keep nwi.38's check that the slot line comes first and once. Change the test's expectation to allow your total line, as an exact regex, not a loose `assertIn`. Check the other assertions in `scripts/test_gate_slot.py` for the same exact-stderr pattern.

Commit as `fix(docket-nwi.51): …`. Then run the full gate (`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`) and record it with `closeout.py gate`. Report with the next report file.

## Read first
- `docket show docket-nwi.51` (For you, Touches, Leaves alone, How to check).
- `scripts/gate.sh`, `scripts/gate_slot.py`, and how `closeout.py gate` runs the gate (`~/dev/utils/skills/skills/dispatch/scripts/closeout.py`, the `gate` subcommand).
- Existing gate logs for measurement: `builds/*/gate*.log` in the main checkout `~/dev/utils/docket` (read only).
- Collision with siblings: `docket show docket-nwi.38` (gates wait for a machine slot in arrival order; reviewed, publishing, also edits `scripts/gate_slot.py`) and `docket show docket-nwi.50` (admission fd signal on gate_slot, not started, blocked on nwi.38).


## Tickets
docket-nwi.51

## Skills
- `diagnosing-bugs` style measurement before any change: write the numbers down first (median and max per step, plus slot wait).
- `tdd` for any change to `gate_slot.py` logging: its Python tests live with the scripts (find them via `scripts/gate.sh`, which runs the script tests).
- `verify-before-claiming` before the report.


## Decisions already made
- Every check the gate runs stays: fmt, clippy, tests, deny, lint floor, guard text, script and mac tests. A speedup must never let a failing check pass.
- Gate ordering on a busy machine is docket-nwi.38's; the build slot count is not in scope.
- `scripts/` is protected; this ticket has the owner's Go for edits to `scripts/gate.sh` and `scripts/gate_slot.py` only, as named in its Touches section. Keep `gate_slot.py` edits to logging (slot wait, total), in a small isolated hunk, because nwi.38 rewrites its queueing and will merge first; say in the report which lines you touched so the merge is easy.
- The fix-round targeted check belongs in the dispatch gate step or brief text, which lives in the skills repo: do not edit skills files. Write the proposed change (exact command and where it goes) in the report under its own heading; the coordinator routes it.
- A shared target directory across worktrees is allowed only if you show it can't serve stale artifacts or deadlock concurrent gates; otherwise prefer per-worktree options (sccache, splitting slow test binaries, tuning jobs/threads).


## Scope and boundaries
In: measurement; gate.sh and gate_slot.py timing logs; whatever makes `cargo test --workspace` slow (compile, link, or specific test binaries such as docket-window), and the cut for it.
Out: what the gate checks; gate ordering (nwi.38); admission fd (nwi.50); slot counts; skills repo files; CI workflow files.
Running siblings: docket-p9m.19.x and nwi.4x publishes run full gates on this machine one at a time; expect load. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- Report has a before/after table from real gate runs at typical load: slot wait, each step, total, for a median gate; the target you set from the first measurement and whether it was met.
- `scripts/gate.sh` output (and its log) records slot wait and total time.
- The cut for `cargo test --workspace` is in, with evidence it still fails on a planted failing test.
- A proposed fix-round targeted-check change is written in the report (command and where it goes), for the coordinator.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.51 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. A timeout spent entirely in the gate queue is not a failure: rerun.
- Report with `## Review notes`; send `[docket-nwi.51 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.51 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.51-gate-time. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
