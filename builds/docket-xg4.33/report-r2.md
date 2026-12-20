# docket-xg4.33: Show Done

The Board now keeps the labels **Show Done** and **Blocked only** in both states. A checkmark and the existing accent treatment show which filter is on. **Show Done** is checked only while the Board shows Done cards. When they are hidden, `Done (N)` stays beside the filters, even with **Blocked only** on. The filter modes, transitions, and stored values did not change.

## Evidence

The rendered-window regression first failed on the original tip with `Done is showing, but the button says Hide Done`. After the fix, `cargo test -p docket-window --locked board_lanes -- --nocapture` passed all 18 tests and `cargo test -p docket-window --locked ticket_filter_clicks -- --nocapture` passed. The new test clicks the actual controls and checks the cards, count, and rendered checkmarks in dark and light. The full workspace gate passed again after the integration merge.

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc bd4427f1d202c05ea1f19b529837b3cecf194e58

Each 1198×560 pair came from the real Docket window in private headless Sway. The capture script verified the running window's source SHA and logged both clicks on each toggle. The **after** filter area matched the owner's chosen image pixel for pixel in all six states. The Board showed three Done cards when checked, no Done cards when unchecked, and only the two blocked cards with **Blocked only** checked.

| State | Before | After |
| --- | --- | --- |
| Done shown, dark | [Before](evidence/compare/done-shown-dark/before.png) | [After](evidence/compare/done-shown-dark/after.png) |
| Done hidden, dark | [Before](evidence/compare/done-hidden-dark/before.png) | [After](evidence/compare/done-hidden-dark/after.png) |
| Blocked only, dark | [Before](evidence/compare/blocked-only-dark/before.png) | [After](evidence/compare/blocked-only-dark/after.png) |
| Done shown, light | [Before](evidence/compare/done-shown-light/before.png) | [After](evidence/compare/done-shown-light/after.png) |
| Done hidden, light | [Before](evidence/compare/done-hidden-light/before.png) | [After](evidence/compare/done-hidden-light/after.png) |
| Blocked only, light | [Before](evidence/compare/blocked-only-light/before.png) | [After](evidence/compare/blocked-only-light/after.png) |

## Review notes

- **Standards:** Ready. `board_heading` reuses the existing control, icon, and state machine. `git diff --check` passed against the merged tip. No findings.
- **Spec:** Ready. The check and selected state track visible lanes without reversing the meaning of a stored filter. The Done count is still visible when the lane is hidden. No findings.
- **Risk:** Not triggered. No persistence, wire, public API, shared config, or concurrency changes. The existing click event names are unchanged.
- **UX:** No issues in the approved filter area. Both buttons keep their width and type treatment across states. A checkmark makes the selected state visible without color. The hidden Done count stays on the same row, and the lanes remain the focus. The cropped pixels match the approved colors and contrast. The added Pairing control outside that area was already present on the integration tip. No separate brand guidance applies. Screen-reader output and live macOS rendering were not checked.

## Try it

In the native window running this build, open the **Board** for an epic with finished cards. Click **Show Done** to show the Done lane and its checkmark. Click again to hide the lane and keep `Done (N)` beside the filters. Click **Blocked only** and confirm that only blocked cards remain while the Done count stays visible.

To replay the verified Atlas fixture without touching the running window, run this in `~/dev/utils/showdone`:

```sh
timeout 45 python3 .pi/show-done/capture.py after .pi/show-done/docket-after --sha bd4427f1d202c05ea1f19b529837b3cecf194e58 --out .pi/show-done/replay
```

The script seeds a temporary ticket repo and captures all six views. The brief excludes browser checks. There is no preview unit, URL, database, browser walkthrough JSON, or recording. No scratch window or capture process remains.

## Final gate

Implementation commit: `490eba56b1c7e8558545e00a3aef410bec97e095`. The merge of `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc` was clean and left the patch unchanged. It touched `input_tests/projects.rs` and `input_tests/wake.rs`, so I reran the gate on merged HEAD `bd4427f1d202c05ea1f19b529837b3cecf194e58`.

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.33 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-xg4.33: ok
gates feat/docket-xg4.33-show-done: ok
```

`gates.json` records exit 0 for the one gate command at that HEAD. `docket check` returned `valid: true`, no errors, and five unrelated warnings. The worktree is clean. No test-agent sessions started. Command terminals `t3kp`, `t3kr`, `t3kt`, `t3kv`, `t3kx`, `t3m0`, `t3m2`, `t3ng`, `t3nh`, and `t3nj` have exited. Publication and ticket close-out remain with the coordinator.
