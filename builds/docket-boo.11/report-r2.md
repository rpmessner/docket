# Tests running on Home

Home shows `Tests running · 12 min` with the static blue dot from option B. A recorded gate pass with no result at 45 minutes moves to Stuck with `No test result after 45 min`. A pass or fail only clears a start for the same head. Reviews with no start line still say `In review` and use the existing two-hour idle rule. `docket ticket-state` reads the same records.

Try it by opening Home while Dispatch runs a review gate. Compare the Finishing up card with `docket ticket-state --json`; the status should return to `In review` once the result is recorded.

| Change | Before | After |
| --- | --- | --- |
| `docket-boo.11/wide` | [1600 × 1000](evidence/gate-f47bef5c-wide-before.png) | [1600 × 1000](evidence/gate-f47bef5c-wide-after.png) |
| `docket-boo.11/narrow` | [Review desk open](evidence/gate-f47bef5c-narrow-before.png) | [Review desk open](evidence/gate-f47bef5c-narrow-after.png) |

Captured: f47bef5c639a68a0f0937db8d33ea4060132748e d13956e45931fbd03508fac0f56aeb78f80cf5c0

Both release builds used the same fictional Harbor fixture, private Sway, and isolated Herdr and forge stubs. The after images match option B pixel for pixel. The capture also checked the four fixture states through `docket ticket-state --json`. No scratch window remains.

The clock tests cover both timeout boundaries. The CLI replay covers legacy records and matching and mismatched results. Formatting and `docket check` passed on `81dfdc6e`.

On `2cacbb92`, Clippy matched the eight Rust 1.101 findings on clean `c72a6777`. The no-desktop build, dependency check, lint floor, text guard, and Python suites passed. The workspace run with private `TMPDIR` stopped at the seven existing slot-window failures (`docket-b0g`). With `XDG_DATA_HOME` also isolated, all seven passed. That full run had 2,811 passes and one failure, `owner_unfixable_picture_offers_send_back`, which failed at the same `saved.is_some()` assertion on clean `c72a6777`.

The full workspace run on `81dfdc6e` with private `TMPDIR` and `XDG_DATA_HOME` had 2,812 passes and one failure: the same Send back assertion from main. The seven `docket-b0g` tests passed with isolated data.

After the docs-only merge, all 14 Home tests passed on `d13956e4`. I did not repeat the full suite.
