# docket-nwi.18: Builds menu allocation

The Builds footer shows running, granted, waiting, and lent slots from the same machine-wide reader as `docket capacity`. The menu shows Total, Guaranteed, and Shared. Workshop reads its own machine. The existing stepper, Clear, dismissal, and save flow stay in place. A repo cap write denied by the filesystem shows `permission denied` instead of the temporary file path.

## Try it

From `~/dev/utils/allocation`, run:

```sh
timeout 180 env DOCKET_CAPTURE_BIN=.pi/product-target/debug/docket DOCKET_CAPTURE_SHA=8658da03065b059eba0cc14d1871254ca13d9500 python3 .pi/capture/drive.py panel far
```

Open `.pi/after/panel.png` and `.pi/after/far-window.png`. Local shows Total 8, Guaranteed 3, and Shared 5. Workshop shows Total 5, Guaranteed 2, and Shared 3. The driver seeds disposable Git repos, starts private headless Sway, clicks the controls, and exits. It uses the local test pointer driver at `/tmp/djwf/vptr/vptr`. No browser, preview unit, URL, database, walkthrough JSON, or video applies to this native check. No preview remains open.

## Evidence

Captured: 7a8bc2ed66e4879d6cd71d016e8c9fdc9365f30e 8658da03065b059eba0cc14d1871254ca13d9500

- Six new PR pairs are under `builds/docket-nwi.18/evidence/compare/{full,lent,panel,crowded,error,far}/{before,after}.png`, in design order. The driver asserted the running window's source SHA for both revisions. The app and ranker were real; the tickets, Herdr replies, and two machine profiles were disposable. The far transport invoked the real CLI in Workshop's profile. The error capture came from a real denied repo cap write.
- The approved width and theme were 1198×760, dark. The full and crowded crops match the approved PNGs pixel for pixel. Lent, panel, and error differ only at the left crop edge, where the fixture's stalled badge appears. Workshop's menu and footer match the pick; the integration branch already added Pair to its header. Extra captures under `evidence/extra/` cover unset, Herdr unavailable, and long names at 280×760. Long names wrap without shrinking. The allocation band groups the two read-only values without a button border (law of common region). Busy and lent use type weight as well as color. No other hierarchy, typography, density, color, or affordance findings in the approved layout.
- RED: the footer tests failed on `Builds: 1`, the ranked `6 running · 1 granted · 3 waiting` line, and the busy and lent notes before each change. GREEN: `cargo test --locked -p docket-cli --test remote --test slots` passed 30 remote and 31 slots tests. `cargo test --locked -p docket-window input_tests::footer_menus` passed 10. The menu tests check a Total edit updates Shared before the next read.
- `docket check` returned `valid: true` and no errors in the ticket checkout. Only existing repository warnings remained. The capture PIDs exited, and Hyprland listed no scratch docket window. No child agents. Labelled command terminals, all exited: `t3d5`, `t3db`, `t3df`, `t3dh`, `t3dk`, `t3dn`, `t3dr`, `t3dt`, `t3dw`, `t3dx`, `t3dy`, `t3f3`, `t3f6`, `t3f8`, `t3f9`, `t3fd`, `t3fh`, `t3g3`, `t3g4`, `t3g5`, `t3g6`, `t3gj`, `t3gm`, `t3gn`, `t3gq`.

## Review notes

- Standards: reviewed against the brief's base and isolated the ticket diff against the merged tip. Kept the existing menu state machine. Fixed the oversized view function and lint violations before the gate. No open Critical or Important findings.
- Spec: covered the six approved states plus unset and loading. The far pane neither reads nor displays Local's allocation. No open Critical or Important findings. Minor: the crowded sentence still uses `slots` when the total is one.
- Risk: the first full gate caught ordinary remote overviews sending a grant notice as a side effect (`gate-fail-1.log`). The fix moved ranking to a separate request advertised by the peer. The original ready-delivery test now passes unchanged. The slot suite proves an allocation read does not lift a coordinator's expired-grant pause. The window rejects replies from a changed route or store. No persisted schema changed. No open Critical or Important findings. A real paired machine and light mode were not tested.

## Final gate

Commits: `08d81ab3` implements Allocation, `6ff53b39` merges the requested integration tip, and `5938cb53` separates the far ranked read from the ordinary overview. No remaining build work. Publication belongs to the coordinator.

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.18 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Gate list, in order: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. The command exited 0 with `check_gate docket-nwi.18: ok` and `gates feat/docket-nwi.18-allocation: ok`. That full gate passed on `5938cb53d00cfc3adaab3f72de9841513f323ce8` against `7eb28887a86cc6be8c6372b81724dcc1fb1d6542`. [Round 3](report-r3.md) records the recapture and focused gates on the new head.

## Copy follow-up

Commit `60b378a0` fixes the minor finding. The crowded menu says `4 projects share 1 slot` when Total is one. The existing crowded footer test failed on that exact label before the fix (`t3gy`). After the fix, `cargo test --locked -p docket-window input_tests::footer_menus` passed all 10 tests (`t3h0`). The test still checks the pictured `4 projects share 3 slots` label, so the crowded capture did not change and was not recaptured. No full re-gate for this copy-only commit, per the coordinator.
