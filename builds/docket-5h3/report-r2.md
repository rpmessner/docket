# docket-5h3 — advisory checks

`advisory_checks = ["mac"]` in tracked `docket.toml` matches the job in `.github/workflows/macos.yml`. A failed or running advisory check no longer changes the approval decision. The row and card show its impact and link to the run. Failed required checks still block and are the only checks included in a fix request. Required running stays Pending, with secondary approval, as confirmed by t1fx.

The existing pull wake asks the coordinator to file a ticket once per URL/head/check per window. The card confirms notification only after successful delivery. The window does not file the ticket itself. No approval receipt, guard, CLI or JSON changes.

## Try it

From `/home/rpmessner/dev/utils/docket-advisory`:

```sh
CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 /usr/sbin/mise exec -- cargo test -p docket-window --locked advisory_
```

Expect three passing tests. The isolated window test clicks the mac run link, opens the card, and clicks Approve with mac failing at 658 and 1198. A failed Linux job removes Approve. The wake test records fake hc sends across refreshes and changes of head and check. To save the raw offscreen frames, set `DOCKET_PANE_SHOTS` to a fresh empty absolute directory on that command. Native GPUI, not a browser app: no preview unit, owner, URL, database, seed, walkthrough or recording.

## Evidence

Pairs under `/home/rpmessner/dev/utils/docket/builds/docket-5h3/evidence/`, row above card:

- warn658: `warn658/before.png` → `warn658/after.png`
- warn1198: `warn1198/before.png` → `warn1198/after.png`
- both658: `both658/before.png` → `both658/after.png`
- both1198: `both1198/before.png` → `both1198/after.png`
- running658: `running658/before.png` → `running658/after.png`
- running1198: `running1198/before.png` → `running1198/after.png`

All 12 captures and six selected mockups had distinct SHA-256 hashes. Offscreen fictional fixtures at the same widths, scaled from 2× and cropped to the desk. For the final before images I compiled the archived 86b7fa1 product with just the headless test fixtures added. Its test confirmed that approval was unavailable for both failure scenarios and available for running. All 12 raw frames matched the earlier pre-UI baseline byte-for-byte.

Differences from the static pictures: actual GPUI font metrics, line spacing, rounded corners, tabs, counts and icons; the frames meet without the mockup spacer. The fixture uses alpha #7, `feat/test-1.1-index`, test-1.1 and a dynamic age instead of atlas #84, batch/12 and atlas-42. Body text adds the scenario name. The wide left side shows the two-project board, not a ticket detail. There is an extra question and no design review panel because the sample has no design evidence requirement. The mixed list also links the Linux run, as the card does. The capture crops out machine and routing chrome, including the fixture's deprecated coordinator-setting banner. No production chrome changes.

## Review against 86b7fa1461e1aaced386c443807f9809827cf7df

- Standards: fixed Clippy findings in config fallback and wake dispatch. Reused the decision machine, theme, launch and coordinator paths. No lint or guard exceptions.
- Spec: red tests reproduced Failing instead of Mergeable and zero notices. Verified exact case, mixed failures, advisory running, required Pending, fix payload, row and card, run target, successful approval and deduplication. Fixed the fixture click that landed on the new run link rather than the row. Confirmed baseline separately against archived base source.
- Risk: policy defaults to all required on missing/unreadable config. No approval writer or verdict changes. Wakes reserve the key before asynchronous delivery and do not treat a parked route as delivery. No persisted record. A failed attempt is not retried on each refresh; restarting the window can notify again. Coordinate the config merge with docket-9fj and the Wake matches with docket-ju3. No open critical or important code findings.

## Verification

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0. All three new tests passed in the gate. Test-result lines total 719 passes including the repeated boundary check, 0 failures, 0 ignored. CLI fixture warnings for missing evidence/recommendation, no compiler warnings. Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (723 tests, 0 expectations)
Ran 10 tests in 0.237s
OK
```

Main-checkout `docket check`: valid, no errors, warnings on ticket state. `git diff --check` clean. Build worktree clean. No scratch terminals or desktop windows opened.

## Not verified

No live GitHub, real approval, live coordinator ticket filing, macOS execution or external merge-policy harness. No push, PR, ticket close or installation. Coordinator owns integration and publication.

## Commits

- `7b59dea631e68a152816bc84b91a6dd2bfac8cef` — setting and rollup
- `5543b10539a1e2c3d6fddacdbc8b25da9de45a40` — coordinator wake
- `a69b27fd4d00cff9766d32d93cfdd72ff725b53c` — UI, headless fixtures and spec
