# docket-4kb.21 — Pull requests in action order

Ready for coordinator verification. Clean branch `feat/docket-4kb.21-pull-order`, HEAD `ba87b52eb3b5ab06f2060c3d73b8bb921ebaf644` (merged integration `1ac434d`). Implementation `89a141fb88546a4ab4ff847117fe21bb3e7ed7e7`; fixture boundary fix `82475bc991fd36e58ba81c92d4e90c45f066a8b2`. No push, PR, or ticket closure.

## Changed

One project and All projects now show enabled Approve first, then other actions (Send back, Send again, Review in Questions), then waiting. Oldest first within each group, then checkout and number. Draft and Pending still offer Approve; conflicts and failed checks still offer Send back. No new UI or eligibility rules. The existing decision machine and the buttons share the action lookup. The list keeps prior positions by checkout and number under the pointer or while a descendant has focus, without freezing card data. New arrivals append during that hold. Tab follows rendered order.

**Count unchanged.** `Pull::waiting` counts Checking or a decision with an available event, not all open PRs or strictly enabled buttons. It includes retryable send-backs, excludes approved and successfully sent-back cards, and doesn't subtract temporary busy states. All projects sums active project counts. The capture shows 4 of 6 both times.

## Evidence

The initial order test failed with chronological 1–12. The final input tests assert 4,6,8 / 2,7,9,10 / 1,3,5,11,12 across all decision states and two scopes. Mouse-down on #2, refresh making #1 ready, then release recorded only #2. Pointer exit promoted #1. Tab/Enter approved the first visual card across a refresh.

Six synthetic requests via guarded `Request::Shot` at 2×. Repeated after integration with the original project row iteration for before, then restored the committed iteration for after. Visually checked both pairs: 1–6 becomes 4,6,2,1,3,5; no divider focus artifact.

- `evidence/order-658/before.png` and `evidence/order-658/after.png`
- `evidence/order-1198/before.png` and `evidence/order-1198/after.png`

## Review

Reviewed against `758421511cfea3d3dd696118acd99117c276d9b7` and checked the integration-relative diff after the merge.

- Standards: fixed the first gate's forge-boundary failure by putting fixture URLs with existing forge test data. The state-machine-skeleton principle kept event availability in the existing decision table; grouping is derived data. No open findings.
- Spec: fixed narrow keyboard traversal through the existing rail handlers. The existing All projects text “Oldest first” now applies within groups; left unchanged under the order-only constraint. No open implementation findings.
- Risk: the sort is a window projection, not a mutation of the feed, storage, wire order or approval checks. Refresh tests above verify target stability. No new concurrency, API or shared configuration. No open findings.

## Final gate

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0 on `ba87b52`. Full log in the build worktree `.pi/order/integrated-gate.log`. The CLI sample question printed missing evidence/recommendation warnings. `docket check` in main: valid, no errors, unrelated warnings. `git diff --check` clean.

```text
test result: ok. 537 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (915 tests, 0 expectations)
Ran 10 tests in 0.433s
OK
```

## Try it

After installation, open Decisions → Pull requests for one project, then All projects. Check that enabled Approve cards precede Send back and waiting cards. Hover during a refresh and move out to let a newly ready card move up. No live approval needed. For a safe replay in this checkout, run `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test -p docket-window --locked pull_buttons::order`.

## Not verified

No live owner window, live GitHub data or real approvals used. Native headless GPUI fixtures only; browser preview, database, walkthrough and video do not apply. No scratch terminals or desktop windows opened. Remaining: coordinator publication and owner verification.
