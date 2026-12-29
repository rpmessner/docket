# docket-1ph.10: Merge main and recapture

Captured: 95bae44f9792765f56b9073db38e6d1b27c5e597 c0e5f0f81a418469beffb0a262a8d2fb44b8af44

Main is merged (`2fa95d60`) with a semantic conflict resolution, the window tests pass, all 14 PNGs and the manifest are recaptured, and the full gate passed at HEAD `c0e5f0f8`.

## Merge and conflict resolution

`git merge --no-ff -m "chore(docket-1ph.10): merge main into feat/docket-1ph.10-failed-delivery" origin/main` (95bae44f) conflicted in `questions.rs`, `wake.rs` and `view/needs_you.rs`, not only `needs_you.rs`. The cause is docket-1ph.16 (e8c504f8), which landed after my base and reworked the same failed-answer code: `Doubt {Settled, Timed, Dismissed}`, `undelivered()`, Resend and Dismiss on the Answered row, and warning text naming the question and terminal. `tickets/docket-1ph.10.md` did not conflict. Resolution, agreed with t5cg:

- `questions/notice.rs`: ported `Doubt` next to the FSM state; `resend()` resets it to `Settled`.
- `questions.rs`: `answer_deliveries` (desk rows and tab tooltip) skips only `Dismissed`. Added main's `undelivered()`, `timed_out_target`, `dismiss_notice` and `Undelivered`. `failed_answers` counts `undelivered()`. `send_answer_notice` takes main's `DeliveryError`; the Resend path uses `delivery::answer_result`.
- `wake.rs`: kept main's control-surface warnings (`coordinator_warning`, `answer_warning`, `timed_warning`) unchanged.
- `view/needs_you.rs`: the empty-list condition keeps both sides' terms (`!has_notices && !has_deliveries && github_sections.is_none()`). I moved the empty-list text into `empty_list_text` because the merged `needs_you_body` exceeded clippy's line limit.

### Merge consequence to know about

On main every unconfirmed answer send is classed Timed (only failures before the send count as refused). The coordinator therefore ruled that Timed shows on the desk: **a timed-out answer now appears on the Review desk as a priority row with Resend, as well as on 1ph.16's Answered row.** Dismissing it on the Answered row removes the desk row too. The same fixture failure under main's rules produced no desk row at all in my first recapture (desk empty, "Nothing is waiting on you"), which is why the ruling changed.

A second consequence: the tab tooltip and the footer now show the picked sentence ("1 answer was not delivered. Choose Resend on the Review desk.") for a timed-out answer as well. 1ph.16's timed-out wording ("may not have reached …") remains on the control surface (`coordinator_warnings`) and the Answered row.

### Shared tests touched

`input_tests/wake/timeout.rs` (3 tests, all 1ph.16's):
- `a_refused_send_still_warns_and_names_both_but_has_no_row_line`: the tab assertion is now the picked sentence; added an assertion that `coordinator_warnings` still carries main's sentence.
- `a_timed_out_send_names_the_question_and_terminal_and_offers_resend_and_dismiss`: the tab warning, at both widths, is now the picked sentence. The control-surface sentence and the row line assertions are unchanged.
- `the_footer_leaves_out_a_coordinator_prefix_that_repeats_the_target`: the footer text is now `<name> · 1 answer was not delivered.\nChoose Resend on the Review desk.` for both coordinator names. The test still shows that no prefix is duplicated, but the terminal is no longer named there.

`input_tests/wake.rs`: two stub outcomes now build `DeliveryError::Refused(…)` after main's signature change; assertions unchanged. These differ from "unchanged" only where the owner's picked tab wording replaces what 1ph.16 showed on the tab.

## Tests

- Window library suite before the last desk change: 1151 passed, 1 failed (the refused-send test, now updated). After the Timed-on-desk change, 2 more 1ph.16 tests needed the updates above; `timeout` tests pass (6/6).
- The failed-delivery and Review desk input tests from earlier rounds pass inside the gate.

## Captures

Built Before at `95bae44f` (plain main) and After at HEAD. The unchanged capture script (made-up Atlas data, stub `hc`, private headless Sway, same sizes, themes and crop bounds) produced all 14 crops. The manifest keys and file names are unchanged; the 14 PNGs overwrite the accepted ones. Scripts and raw captures are in `.pi/r7/` in the build worktree.

`magick compare -metric AE`, new After against the accepted After:

| Crop | AE | Caused by main |
| --- | ---: | --- |
| `single-1198-dark` | 0 | — |
| `mixed-1198-dark` | 13.49 | No: the date digit of the ordinary question ("12-23" became "12-24"), the fixture stamps today's date |
| `single-658-light` | 0 | — |
| `mixed-658-light` | 13.13 | No: the same date digit |
| `tooltip-1198-dark` | 0 | — |
| `tooltip-658-light` | 0 | — |
| `uncertain-1198-dark` (extra) | 0 | — |

Before against the accepted Before: `single-1198-dark`, both tooltips and `uncertain` are 0. `mixed-1198-dark` (13.49) and `mixed-658-light` (21.60) are the same date digit, and `single-658-light` (2887.84) is main's doing: in plain main the empty-state block now sits about 16 px lower in the 658 light desk. The new After matches the owner's pick: the single captures show count 1 and a tinted priority row with Resend, the mixed captures show 2 and keep the ordinary question, and both tooltips keep the coordinator line and add the warning sentence.

A first After build, before the Timed ruling, differed by 2,483 to 7,981 px (no desk row, empty desk). I stopped and reported it; the superseded images were never installed.

## Final gate

`cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.10 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates feat/docket-1ph.10-failed-delivery: ok`, exit 0, at HEAD `c0e5f0f8`.

Two earlier gate runs failed and were fixed: (1) `cargo fmt` on my merge resolution, (2) clippy (`too_many_lines`, a missing semicolon). A third run failed 10 window tests with "Disk quota exceeded" on `/tmp` (7.2G was free afterwards); it passed unchanged on rerun, so I treat that as a transient environment limit.

## Review notes

- **Standards:** no protected files touched. The only helper added is `empty_list_text`, forced by clippy. No new dependencies. `cargo fmt --all` and clippy pass in the gate.
- **Spec:** every desk row case in the brief holds: one undelivered answer lists a priority row with Resend, counts 1 and never says "Nothing is waiting on you". With an ordinary question the count is 2 and the question stays. Resend clears the row and the `!` (existing tests). The tab tooltip has the coordinator line and the warning. A failed approval or Go mark uses the same row as before the merge (unchanged by this round).
- **Risk:** the Timed-on-desk ruling changes 1ph.16's visible outcome for timed-out sends (second place it shows, Dismiss removes both). Failures from my first run (`DeliveryError` signature) were compile-time only. No persistence or wire format changed.
- **Unverified:** live Herdr delivery, keyboard and screen-reader behaviour; the owner has not seen a timed-out answer on the desk, only the failed-delivery picture.

## Try it

Native fixture only; no preview unit, URL, database, walkthrough or video applies. To replay, from the build worktree run `python3 .pi/delivery-capture.py .pi/r7/docket-after .pi/delivery-pointer .pi/r7/try-mixed 1198 dark mixed` and open `.pi/r7/try-mixed/desk.png`. Expect **All decisions · 2** with **Resend** above the ordinary question.
