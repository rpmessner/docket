# docket-v2q.4 — non-login Herdr lookup

## Summary

Visual change: On a far read with a stripped PATH, a live project shows Focus instead of an unavailable footer. Existing Start and Resume controls remain tied to verified absence and history. A missing executable says “Herdr's hc not found at ~/.local/bin/hc or on PATH” without offering actions.

Reused PR 296's platform lookup for Linux and macOS. Herdr and the remote launcher inherit PATH first, then the user install and Homebrew/local directories. No shell or process-wide PATH change. CLI global and repo reports distinguish missing hc from an unresponsive client. Missing-client reads stay incomplete during reconciliation.

Branch `fix/docket-v2q.4-far-hc-path` (clean, not pushed):
- `75932707754a2f37a1f5b7179192b3aa6f826863` lookup, CLI, far reporting, tests
- `cee60806220fc40af389fa99e45640e6c8507a8e` preserve incomplete reads for retries and wakes

- `c64860b1bd61ced97314666fb496ba961aa000f4` merge of `origin/feat/docket-dnc.37.3-split-desk` at `1f3b796e262759a8baf5c5fbc0f505fea23f9df2` (PR 296 included)

- `26114ab7b6ded4d5cd532bae0584014381acf6fb` merge of `7610e467a3e2109b58852065c8f5b6aede52b2fa` into PR 306. Resolved the only conflict in `machines/view/coordinators.rs` by retaining the integration tip's timed age and matching `Trouble { reason, .. }`.
- `9279e0c3a18bc7176e9af64dfb9768791cd7388d` cherry-pick of `ab2f89be3cf96f57cb9cd1f51dead0b8432ae295` as requested. Only `input_tests/board_lanes.rs` changed, verified identical to the supplied fix.

- `ea9283f890a0cf0f212c34641bdc5bb9baebe86c` merge of `22dd73b3` (PR 309). Resolved the only conflict in `docket-core/src/herdr.rs`. Linux sets the child PATH on 309's reusable `Client::Desktop`; macOS still calls `mac::checked_client` once per snapshot. No changes to read budgets, timeout retry, or the separate history and live deadlines.

## Evidence

Captured: 1c1937b2ec5bd116ee19a7dfde5bf93d5a3cb497 f4c295c6d10406cd28225822af664d2968a220b8

Final merge `f4c295c6` integrated PRs 315 and 316 without conflicts. All eight images were recaptured and the full gate passed on the merged tree.

The focused tests `mac_snapshots_probe_once_and_recheck_on_refresh` (recorded Mac behavior, including timeout and refresh) and `non_login_coordinator_reads_find_user_install_or_explain_its_absence` both passed separately and in the full gate. The live desktop probe below was last run on `ea9283f8`.

Installed CLI under the stripped PATH reproduced global offline and active repos unreachable. The new scratch-HOME test failed before implementation (null instead of t8), then passed for the fake in `.local/bin`, a failed history command, and removal of the executable, through both the CLI and far snapshot. Live desktop probe with this checkout's binary:

```sh
env -i HOME=$HOME PATH=/usr/bin:/bin ~/dev/utils/docket-farhc/target/debug/docket coordinator --json
```
```json
{"global":{"source":"global","address":"t1dx"},"~/dev/dotfiles":{"source":"own","address":"t16s"},"~/dev/games/gw2":{"source":"parked"},"~/dev/games/wow-addons/we_go_next_dev":{"source":"parked"},"~/dev/music/form-engine":{"source":"parked"},"~/dev/utils/docket":{"source":"own","address":"t1fx"},"~/dev/utils/skills":{"source":"own","address":"t75"}}
```

`evidence/manifest.json`: eight inspected GPUI offscreen fixtures at 658 and 1198. Recaptured before from archived `1c1937b2` production sources with test-only instrumentation: `Coordinator::observe` with NotFound returned Offline. Used separate build targets for the baseline and merged head `f4c295c6`. The new board and footer are visible in the captures and Focus is present after the fix. Extras show the missing client and Local. Both `far_coordinators` and `machine_switch` passed, including recorded Focus to work_mac/t7, Start and Resume. No scratch terminals or desktop windows opened.

## Review notes

Initially reviewed against `8231333585d7a0eda8b82ee639f8e8f96e7611d2`; reviewed the integrated delta against `1c1937b2` (13 feature source/test files). No new findings.

- Standards: fixed typed JSON decoding and test size after Clippy. Existing machine and controls reused. No outstanding findings.
- Spec: stripped PATH resolves real addresses. No executable gives unreachable plus reason for global and project, far Trouble instead of Offline. A failing history command still yields Offline. No Mac session driven.
- Risk: fixed an important issue in the initial diff: Trouble normally means a completed read. Missing hc cannot prove a changed session. `Presence::incomplete()` now guards both version comparisons and wake settlement, tested through serialized far reads. The additive `incomplete` field defaults to false and is omitted for ordinary Trouble. Older windows can display the reason but do not know the new guard. No persistent record changes. CLI consumers must accept global `source: unreachable` for missing hc.

## Merge and remaining work

Merged PR 296 via the integration tip. Resolved all four conflicts, keeping its search implementation, preflight, launch prefix and fixture isolation. `desktop_path` remains Mac-only; `client_path` shares lookup with Linux hc and far launches. The gate caught 296's prior Mac-only capacity expectation; updated it to verify Linux reports the recorded build too. Both that test and the Mac passive-probe recorder passed. The latest merge preserves v2q.3's labels. The board test fix is now in the integration tip. Not installed or tested on my_mac; real Mac-to-desktop focus remains an owner check.

## Try it

Run the probe above. After coordinator installation, select the desktop's docket project on my_mac and press Focus; expect the desktop coordinator terminal. Native GPUI, no browser unit, owner, URL, database, seed, walkthrough or video. Replay from this checkout:

```sh
shots=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_MACHINE_SHOTS="$shots" cargo test -p docket-window --lib --locked -- far_coordinators machine_switch
```

## Final gate

`docket check` in main: valid, no errors, unrelated ticket warnings. `git diff --check` clean. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 after integration and review fixes. Full output in `target/gate-1c1937b2.log` in the build checkout. Final checks:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (1097 tests, 0 expectations)
Ran 10 tests in 0.288s
OK
Ran 29 tests in 0.082s
OK
```
