# Brief: docket-xg4.47

## This build
- Ticket: docket-xg4.47
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-xg4.47-stalled-checks on test/docket-xg4.47-stalled-checks
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.47-stalled-checks
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-xg4.47/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Three window tests that only the closed pull request 479 had are kept on `main`, so a later change cannot quietly break the footer's stalled button. Nothing a user sees changes.


## This round
The coordinator is t5cg. Your report is accepted except for the gate. The `host_protocol_stays_in_forge` failure was fixed on main by docket-p9m.19.9 (#506), and main has moved well past it.

1. Merge the cached `origin/main` into your branch (commit message `chore(docket-xg4.47): merge main into test/docket-xg4.47-stalled-checks`). Rerun your 11 focused footer tests.
2. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Run the final gate once, from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.47 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. A timeout spent entirely in the gate queue is not a failure: rerun it.
3. Report to the path in this brief: the merge head, the focused tests, the gate result and `## Review notes`. Send `[docket-xg4.47 report] PATH` to t5cg. Don't push.

Running siblings: docket-nwi.51 (gate timing; also running full gates), and the publish queue runs one gate at a time from the main checkout.

## Read first
- `AGENTS.md`; `docket show docket-xg4.47` in `~/dev/utils/docket`; `builds/docket-xg4.37.2/report-r2.md` section B (the three assertions, with the nearest existing test and fixture for each).
- `crates/docket-window/src/input_tests/footer_scope.rs` and `stalled_display.rs` on `main`.


## Tickets
docket-xg4.47

## Skills
- `tdd`: these are guard tests for behavior `main` already has, so each must pass on `main` and fail when you break its guarded behavior by hand. Report for each test exactly how you broke it and the failure it gave, then restore the product code.
- `verify-before-claiming`.


## Decisions already made
- The three tests, under `crates/docket-window/src/input_tests/`: (1) the full "N stalled" label lies inside its button at 1198 dark and 658 light, next to `capacity_has_scope_at_both_footer_widths`; (2) a visible non-zero stalled button disappears when the live build reading goes from known to unknown in the same session, reusing `stalled_display.rs` `fixture`; (3) an unreadable question does not raise the displayed count ("4 stalled", not "5 stalled"), next to `unreadable_hold_and_question_are_blocked_on_board_and_list`.
- If a test fails on `main`, that is a finding: stop and tell me, don't change product code.


## Scope and boundaries
- Window tests only. No product code, no protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). That main currently fails the full gate on a test file from pull request 505; docket-p9m.19.9 (pull request 506) fixes it. If your gate fails only on `host_protocol_stays_in_forge` or the text guard's `#[ignore]` lines in `collision_model.rs`, stop and tell me instead of fixing them.
- The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings: docket-xg4.43 (Board card gap pictures), docket-xg4.41, docket-gi0, docket-1ph.12, docket-1ph.13, docket-jh1, docket-e7x.6.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- The three tests pass on this branch, and each failed when its guarded behavior was broken by hand.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.47 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-xg4.47 report] PATH`, with a `## Review notes` section. Small.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.47 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-xg4.47-stalled-checks. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
