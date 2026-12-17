# docket-x44 — Pull request recovery

## What changed

PR #316 read `resources.graphql.reset` but not `remaining`. A primary-looking error therefore blocked every checkout until reset even with 3,190 points left. Its loose substring check could misclassify unrelated stderr. A recognized secondary error actually took a fixed two-minute pause, ignoring Retry-After. Both the scheduler and worker blocked Refresh. The original desktop stderr wasn't retained, so the exact triggering answer is unknown.

Only a confirmed zero with a valid upcoming reset now gets the timed notice. Other limit answers use Retry-After seconds when visible in gh stderr, otherwise 60/120/240/480 seconds. The existing tick retries automatically. Refresh bypasses both checks for one listing of the displayed checkout. Success clears the pause unless a newer throttle intervened.

When `docket pull show` verifies CLOSED or MERGED, it sends the exact URL to the running window. That removes cached cards immediately without another GitHub call, retains context for existing wake checks and prevents an older in-flight list from restoring the card. A newer successful listing can show a reopened pull.

## Evidence

Stubbed gh reproduced the incorrect 3,190-point wait, missed 30-second retry, blocked manual attempt and false rate-limit message before the fix. The zero-point wait already worked. Regression tests passed for those cases, ordinary offline failures, repeated throttles, concurrent results, the CLI socket message for both terminal states and the window race. Timing checks advanced the scheduler wall clock, not a live desktop clock. `docket check` in the main checkout returned valid, no errors, unrelated warnings. `git diff --check` passed.

## Review notes

Compared with 208119542c109f26312bb54967a7b2cca3d544a8, in session.

- Standards: made manual bypass an explicit refresh-machine effect, fixed lint failures without exceptions and used typed wire decoding in tests. No open important findings.
- Spec: corrected Refresh to use the displayed decision checkout rather than the selected project index. Confirmed the long notice only for zero, short retry and automatic recovery otherwise. No visual redesign.
- Risk: a late success must not clear a newer throttle, and a stale listing must not resurrect a withdrawn card. Both covered. The additive `pull_finished` request changes no stored records, approval verdicts or CLI JSON. Notification is best effort: an older or absent window, or ambiguous windows without DOCKET_WINDOW_PID, fall back to polling. A raw external gh command alone isn't an observed docket result; coordinators should run `docket pull show URL` after close/merge as documented.

## Remaining work

No build work outstanding. No live GitHub, desktop, browser or scratch terminal sessions. Real-world recovery and which headers gh forwards remain unverified. Integration moved during the build; coordinator owns integration and publication.

## Commits

- d96def037a1561eb4abc150f6ca1691fd57ee92e — quota-aware back-off
- c0f23339a79e09235a4e7ac5ac306fc2d1d797da — verified terminal pull notifications
- a529ade04c6f6255a0528368e97762a9ad0327a4 — manual scope, state machine and concurrency tests

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Rust test summaries: 1,096 passed, 0 failed, 0 ignored including the separate boundary run. Full output: `/tmp/docket-x44-gate4.log`.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (1106 tests, 0 expectations)
Ran 10 tests in 0.250s
OK
Ran 29 tests in 0.077s
OK
```
