# docket-nwi.18: Allocation comparison recapture

Merged the new cached integration tip without conflicts or a fetch. Merge commit `a7803b5a9891f5ff3d0212281ff271d4da071897` supersedes the comparison at `8658da03`. The merge brings in #433 and #434; there are no manual code edits. Nothing was pushed.

## Evidence

Captured: fd7d5635b5dca69fc93b991c6cb367b2aac1bc21 a7803b5a9891f5ff3d0212281ff271d4da071897

- Replaced and inspected all six pairs in `evidence/compare/{full,lent,panel,crowded,error,far}/{before,after}.png`. Both headless Sway runs asserted the running window's full source SHA for each scenario. All pairs use the same dark 1198×760 window and matching crop: 640×54 for full and lent, 640×285 for panel, crowded and error, and the whole window for far.
- Full and crowded match the approved images pixel for pixel. Lent, panel and error differ only in a 12×26 patch at the left edge where the fixture's stalled badge appears. The bottom 285 pixels of Workshop match the approved image exactly, including its own allocation of 5 / 2 / 3. The header includes the integration branch's Pair control. The error came from a real denied write in a disposable repo.
- The build from the exact integration archive, the merged binary build and both capture runs exited 0.
- All capture PIDs exited. Hyprland showed only the existing desktop docket window, with no scratch runtime. No child agents. Labelled command terminals for this recapture, all exited: `t3j0`, `t3j1`, `t3j2`, `t3j3`, `t3j4`.

## Review notes

- **Standards:** Reviewed against the brief's base `4693bad7` and isolated the Allocation diff against `fd7d5635`. `git diff --check fd7d5635...HEAD` passed; the older base includes an inherited blank line at EOF in `builds/docket-6wr/brief-r3.md`. The merge leaves the menu state machine alone. No Critical or Important findings. Unrelated integration features were not re-reviewed.
- **Spec:** Inspected each approved state. Busy and lent remain distinct without adding controls; the recessed band groups the read-only counts (common region) while steppers still look actionable. Crowded copy and inline error remain readable; no new hierarchy, composition or affordance findings. The focused footer suite also checks the singular slot copy and recalculation after a Total edit. Light mode was not rechecked.
- **Risk:** The separate far allocation read preserves plain-overview behavior and does not lift an expired-grant pause. The remote and slots suites passed, including the regression checks for those boundaries. Workshop used a disposable fixture with the real CLI on both sides, not a physical paired machine. No open Critical or Important findings.

## Final gate

Run from `~/dev/utils/docket` with `python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.18`, passing these `--gate` commands in order:

```sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --locked -p docket-window input_tests::footer_menus
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --locked -p docket-cli --test remote --test slots
```

Both exited 0 at `a7803b5a9891f5ff3d0212281ff271d4da071897`. Output: `check_gate docket-nwi.18: ok` and `gates feat/docket-nwi.18-allocation: ok`. `gates.json` records the exact commands and revisions. No new full gate per the clean-merge exception in this round. No remaining build work; publication belongs to the coordinator.

## Try it

From `~/dev/utils/allocation`:

```sh
timeout 180 env DOCKET_CAPTURE_BIN=.pi/product-target/debug/docket DOCKET_CAPTURE_SHA=a7803b5a9891f5ff3d0212281ff271d4da071897 python3 .pi/capture/drive.py panel far
```

Open `.pi/after/panel.png` and `.pi/after/far-window.png`. Local shows Total 8, Guaranteed 3 and Shared 5; Workshop shows Total 5, Guaranteed 2 and Shared 3. The driver seeds disposable Git repos, starts the native window in private headless Sway, captures the menu, and exits. No preview unit, URL, database, browser walkthrough or video applies.
