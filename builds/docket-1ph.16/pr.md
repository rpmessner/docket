## Summary

When an answer's notice times out, the footer warning names the question and the terminal it went to, and the answered row in History offers Resend and Dismiss. Dismiss clears the line, the warning and the project tab's "!" without a restart.

```diff
 footer warning (one timed-out answer)
-  Answers waiting for atlas: 1. Choose Resend in Questions.
+  "Default map layer" may not have reached docket-chat (t28)      (wide)
+  "Default map layer" → docket-chat (t28)?                         (narrow)
 History → Answered questions row
   12-23  Multiple choice  Default map layer  Terrain  map-4
+  ! May not have reached docket-chat (t28) · Resend · Dismiss
```

Tickets: docket-1ph.16
Design: docket-1ph.16 docket-q-4db1110f020b9ce0 61d6711551a2df38c04ceaa5ec8c6dd933e6f6bac902da983a498c1046f636eb Name the question and terminal (mockup)
Visual change: docket-1ph.16/warning-1198-dark: The footer warning names the question and the terminal it may not have reached.
Visual change: docket-1ph.16/warning-658-light: The narrow window shows the short form, question and terminal with a question mark.
Visual change: docket-1ph.16/history-1198-dark: The timed-out answer's History row keeps its columns and adds the may-not-have-reached line with Resend and Dismiss.
Visual change: docket-1ph.16/history-658-light: The same row in the narrow light window.
Visual change: docket-1ph.16/dismissed-1198-dark: After Dismiss the line and the "!" are gone.
Visual change: docket-1ph.16/dismissed-658-light: The same after Dismiss in the narrow light window.

- A timed-out send (`DeliveryError::Uncertain`) is kept apart from a refused one. A refused send still counts as undelivered and warns, now naming the question and the terminal: `Answer "Title" not delivered to <terminal>. Choose Resend in Questions.`
- Notice targets read `name (address)`, e.g. `docket-chat (t28)`, so the "sent to / not delivered to" card text changes the same way.
- The coordinator prefix is left out of the footer when it would repeat the target's name.

## Try it

Answer a question whose asking terminal is slow to take the notice (or stop it), wait for the send to time out, and look at the footer: it names the question and the terminal. Open Review desk → History → Answered questions: the row has Resend and Dismiss. Press Dismiss: the line, the warning and the "!" go away.

## Evidence

Tests in `crates/docket-window/src/input_tests/wake/timeout.rs`, red before the change (the warning still read "Answers waiting for alpha: 1…", no row line), green after:

- `a_timed_out_send_names_the_question_and_terminal_and_offers_resend_and_dismiss` (full sentence at 1198, short form at 658)
- `a_refused_send_still_warns_and_names_both_but_has_no_row_line`
- `dismiss_clears_the_row_line_the_warning_and_the_mark_without_a_restart`
- `resend_from_history_retries_delivery_and_clears_the_line`
- `the_footer_leaves_out_a_coordinator_prefix_that_repeats_the_target`

Pictures are from the real build in a private headless Sway with made-up "atlas" data and a stub whose send times out.

Captured: b0731817059d58c9b8c74145e63ee9b9914a483e ec2d3490442ee55eb220309c768bc6eaa00df3cf

Final gate: `scripts/gate.sh` through `closeout.py gate`, passing at ec2d3490.

Not covered: the delivery state is in memory as before, so a restart forgets a timed-out notice and its Dismiss. With several timed-out answers the footer keeps the count text.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

Window-only apart from the notice target label (`name (address)`) in docket-core; delivery itself is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
