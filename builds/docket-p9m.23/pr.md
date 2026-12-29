## Summary

Tickets: docket-p9m.23
Design: docket-p9m.23 docket-q-e1c65acdc7af0807 2440f38e645571c3718d54cb8f16200ca137771d34b518675e548c7221c009f9 Requirements row
Visual change: docket-p9m.23/automatic-1198-dark: a card docket already sent back shows the receipt (when, and the recorded blocker) above its requirements, and Send back gives way to "Already sent back / Needs new commit", at 1198 dark
Visual change: docket-p9m.23/owner-1198-dark: the same receipt for a conflict send-back, at 1198 dark
Visual change: docket-p9m.23/automatic-658-light: the automatic receipt at 658 light
Visual change: docket-p9m.23/owner-658-light: the conflict receipt at 658 light

On a pull request card that had already been sent back, Send back stayed on the card and the click did nothing visible. On the Mac, docket had sent the card back automatically eight minutes earlier because its Before picture was 9,509 px tall, but the card never picked up the receipt. Now the click reloads the record.

```diff
 Send back clicked on a card
+  reload the saved record for this pull request and head
+    undelivered -> recheck the card still allows Send back, then one more attempt
+    delivered   -> show the receipt; Send back disappears
 receipt (below the requirement chips, before Pictures)
+  "Sent back · <time>" and the recorded blockers, in the window's own wording and numbers
+  names the change only when the card has several
+  beside disabled Approve on Local: "Already sent back / Needs new commit"
```

The record format, the CLI and `Attempt::publish`'s refusal rules are unchanged. docket doesn't record who sent a card back or a typed reason, so the receipt shows neither (docket-p9m.24 asks for that).

## Try it

After installing, open a pull request card that docket has already sent back. The receipt sits above its requirements with the time and the blocker. Send back is gone, and "Already sent back / Needs new commit" sits beside the disabled Approve on Local.

## Evidence

Captured: 679b574191c8939b34a607dca786712578865c73 41a3e0059136fb97e84ba44123d244208de0aa30

Captured in a private headless Sway, using the design round's made-up "harbour" cards (an oversized picture and a conflict). An ordinary card is pixel-identical before and after at both widths.

- **Before:** an undelivered stale card sent no notice, a delivered one showed no receipt, and the receipt printed the raw blocker (`Too tall: 9509 pixels. Limit: 8192.`).
- **After:** these tests failed first and pass now:
  - `stale_card_sends_after_loading_an_undelivered_request`;
  - `delivered_request_replaces_the_stale_send_back_action`, which clicks again and checks that nothing is sent and the record is unchanged;
  - `send_back_receipt_formats_saved_picture_dimensions`.

  29 window tests pass, including `receipt_formats_only_recorded_size_diagnostics`, which leaves unrecognized old blockers as they are. The gate passed at the head.
- **Not verified:** a live Mac deployment or a real delivery.

## Merge Danger

**Door:** two-way

**Blast Radius:** pull-request-cards

The head lock still guards both attempts, and each uses the record it actually read. A delivered record is never rewritten or sent again.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
