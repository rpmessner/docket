# docket-dnc.37.3 round 7 — Go wake retry merge review

**The six failures came from stale click coordinates, not the retry logic.** On `d8bea07` all six failed at `busy_queue` with an empty send log instead of `refused`. The helper now clicks `test-1.1` and `Mark go` by their rendered targets. No production code changed.

`Shell.wakes` is already keyed by checkout path, independent of the parked Go panels. Dispatch checks the destination and batch identity on completion; retries recheck the queue across checkouts. The drawer, Go tab and confirmed batch write marks which feed the same queue on refresh.

- `go_tab_retries_single_and_batch_while_another_checkout_is_open` exercises **Mark go** and **Mark all go → Confirm** with two tickets. The recording `hc` refuses once, then accepts exactly one wake with the expected IDs while Beta is active. Returning to Alpha, refreshing and advancing another eight seconds do not duplicate it.
- `ambiguous_until_claimed` now switches to Beta before Alpha’s retry. Only Alpha shows a warning mark; claiming its ticket clears it while Beta is still selected. Returning to Alpha does not revive or resend the uncertain wake.
- All 23 wake tests passed, including the six named regressions. The full gate passed on the final tree: 164 window tests, no failures. `git diff --check d8bea07..HEAD` clean. `docket check` valid with one warning after merging main: **stale Go mark on closed ticket `docket-b1n`**. Left the owner’s mark untouched.

## Footer captures

GPUI scratch fixtures, recording `hc`, virtual retry clock, 2× scale. Both warnings fit beside Builds, wrapping to two lines at 658 and one at 1198. Inactive Alpha retains the `!` while Beta’s footer stays clear. No desktop windows launched or real notices sent.

| Logical width | Refusals exhausted | Uncertain | Inactive |
| --- | --- | --- | --- |
| 658 | [Failed](evidence/r7-658-failed.png) | [Uncertain](evidence/r7-658-uncertain.png) | [Beta](evidence/r7-658-inactive.png) |
| 1198 | [Failed](evidence/r7-1198-failed.png) | [Uncertain](evidence/r7-1198-uncertain.png) | [Beta](evidence/r7-1198-inactive.png) |

## Commits and checks

- `f218e326e3b31c61137650b29064fcbf8dbfcfe7` — named controls and cross-checkout retry tests.
- `a3513db5d001fe6b80db5f97b94c845c8c46f86a` — merged `origin/main` at `0df3b2e`; only the b1n build records and ticket changed.
- `eca36759a09988d222932441d5e865bd670b35e8` — use `create_new` for the second fixture ticket after Clippy flagged `fs::write`.

Clean worktree, no push. `scripts/gate.sh` exit 0 (`target/r7-gate2`):

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (291 tests, 0 expectations)
Ran 10 tests in 0.344s
OK
```
