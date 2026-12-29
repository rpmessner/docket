# docket-c9s.7: merge main (with #578 and #577) and recapture

Captured: 0456d745106f3dd46257d12b013cb8b2dca4ce0b 1312938fbd604d3ffc026d664bdeb22edacf4865

Cached `origin/main` is `0456d745`. It contains "Merge pull request #578" (`ecb82b86`, docket-c9s.6) and "Merge pull request #577" (`89368c77`, docket-xg4.49). I merged it into `feat/docket-c9s.7-origin`; the merge commit is `1312938fbd604d3ffc026d664bdeb22edacf4865`. Not pushed. No other changes.

## Conflict

One textual conflict, in the `docket_core` import at the top of `crates/docket-window/src/go/view/context.rs`. I kept both sides: my `Provenance` and `SourceKind` plus c9s.6's `slots::reading::{Forecast, Reading}`. `crates/docket-window/src/input_tests/new_decisions/context.rs` auto-merged. Both sets of tests are kept: c9s.6's queue-hint tests and my provenance row tests. The queue hint code and the `raised()` row code live in different functions, so the muted hint under the Queue counts and the Raised by / Source lines are both present.

`cargo test -p docket-window` after the merge: 1139 passed, 0 failed.

## Pictures

Before = a separate build of `origin/main` `0456d745`; after = this head `1312938f`. Private headless Sway, same made-up Relay fixture, `launcher.json` only in the fixture home, same tight crops as round 3. I looked at the full frames at 1198 dark and 658 light for the after side, and the 1198 dark before crop. Raised by and Source align on the three attributed rows; the older ticket keeps `Origin · Filed Dec 18`.

The fixture shows no c9s.6 hint. Herdr is offline in the fixture, so there is no queue forecast to render, and the hint appears only with one. The two features are covered together by the merged tests, not by the pictures.

`~/dev/utils/docket/builds/docket-c9s.7/evidence/manifest.json` (a list of two rows, absolute paths, updated in place):
- `origin-1198-dark`: `~/dev/utils/docket/builds/docket-c9s.7/evidence/origin-1198-dark-before.png`, `~/dev/utils/docket/builds/docket-c9s.7/evidence/origin-1198-dark-after.png`
- `origin-658-light`: `~/dev/utils/docket/builds/docket-c9s.7/evidence/origin-658-light-before.png`, `~/dev/utils/docket/builds/docket-c9s.7/evidence/origin-658-light-after.png`

## Gate

Command list (one gate): `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, run as `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.7 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.

Passed (exit 0) at HEAD `1312938fbd604d3ffc026d664bdeb22edacf4865`. `gates.json` tip and base (`0456d745`) match. Timing: fmt 2s, clippy 19s, test 792s, deny 1s, lint-floor 0s, guard-text 1s, script-tests 27s, mac-tests 1s. Gate terminal `t7t6` has exited. No test sessions started. The scratch Sway and Docket processes from the captures have exited.

## Review notes

Only a conflict resolution in one import and recaptured pictures this round. The review in `report-r2.md` (Standards, Spec and Risk findings, rollout behaviour for paired and older readers, the `docket new --provenance` flag for skills to adopt) stands. Unverified: the row with c9s.6's hint and provenance together is checked by tests, not by a picture, because the fixture has no queue forecast.
