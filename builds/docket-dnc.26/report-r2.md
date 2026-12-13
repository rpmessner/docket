# docket-dnc.26 · Stack integration

Normal merge `e090cde9a75facd578698a24c84be07e7dc60496`, parents `b91e16c1bdf13e65d0084e1aaf151429aef9bffe` and `b9d48a905a2cc812ba82205d1b61cfa195e42ded`. Clean `feat/docket-dnc.26-open-evidence`. Hooks passed. No rebase, push or PR.

Resolved `catalog.rs`, `input_tests.rs`, `questions.rs` and `questions/cards.rs`. Kept Timeline navigation and sends, notice Result reasons, `question_exits` and the evidence viewer. Evidence errors now share the card-local error surface. Receipt and Leaving render the ask and evidence as inert text; `ui send evidence` refuses an exiting card before routing.

## Changes outside evidence

Reproduced `pending_reopen_notice_does_not_block_a_new_answer` failing after conflict resolution. The unconditional exit guard blocked the reopen before the store saw it.

- `questions.rs`: compare the requested core action (including payload) with the last history entry during an exit. Only the same response gets the duplicate refusal. Other responses still pass through core transition, validation and stale-write checks. Every successful publication, including Reopen, starts a new receipt. No changes to core, notice delivery, retry eligibility or Timeline relative to stack/tip.
- `questions/feedback.rs`: carry over the prior exit's measured height on replacement. The existing per-receipt token keeps the previous timer from advancing its successor.
- `input_tests.rs`: added `reopen_during_receipt_restarts_the_timer_and_allows_the_same_answer_again` covering duplicate refusals, Accept → Reopen → Accept, old deadlines and another reopen during Leaving. Extended the scratch question helper to accept an evidence name and added `receipt_ignores_image_clicks_and_refuses_evidence_send` using the same GPUI hitbox before and after publication. Original pending-notice and feedback tests retained unchanged.

## Verification

Scratch `receipt-demo`, no asker, external opens suppressed. Checked `ui state` PID 2487129 and Hyprland workspace 15 before driving. Timeline → TimelineReading → Timeline worked. `ui send evidence` on the open question returned `viewer: chart.png`. After closing and accepting, the same send returned “Wait for the receipt to finish before opening evidence.” State still showed Receipt without a viewer. Reopen then Accept each produced Receipt; duplicate Accept refused. Captures: `evidence/viewer-r2.png`, `evidence/receipt-r2.png`, `evidence/reopen-r2.png`. The live check used the socket; the headless GPUI test dispatched pointer clicks. No real question touched.

Closed immediately after the check. `ps` showed no PID 2487129; checked `hyprctl clients -j` against each docket PID's `/proc/<pid>/environ` for `/tmp/dnc26-r2.4y4nsI/run` before reporting: `scratch matches []`.

`docket check` valid, `git diff --check` clean, `DOCKET_NO_EXTERNAL_OPEN=1 scripts/gate.sh` exit 0 (49 window tests; `/tmp/dnc26-r2-gate.log`).

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (148 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.221s

OK
```

## Try it

Run `cargo test -p docket-window --locked --lib receipt` and `cargo test -p docket-window --locked --lib pending_reopen`. Both should pass without a desktop window or live notices.
