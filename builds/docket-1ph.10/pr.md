## Summary

Tickets: docket-1ph.10
Design: docket-1ph.10 docket-q-911c51e08d2ba0d0 86a747575552855c983086bd6f8286e43b7d97ade780f0f445f8b96920e8a289 Priority row
Visual change: docket-1ph.10/single-1198-dark: a failed delivery is a counted priority row with Resend at the top of the Review desk, at 1198 dark
Visual change: docket-1ph.10/mixed-1198-dark: the priority row sits above ordinary decisions and both count, at 1198 dark
Visual change: docket-1ph.10/single-658-light: the single failed delivery at 658 light
Visual change: docket-1ph.10/mixed-658-light: the mixed desk at 658 light
Visual change: docket-1ph.10/tooltip-1198-dark: the project tab's ! tooltip keeps the coordinator and points to Resend on the Review desk, at 1198 dark
Visual change: docket-1ph.10/tooltip-658-light: the same tooltip at 658 light

A delivery that failed used to show only as a `!` on the project tab and a line in History. Now it's a decision on the Review desk, where you already look.

```diff
 Review desk → All decisions (count includes priority rows)
+  priority rows, above ordinary decisions:
+    answer not delivered            -> Resend   (re-sends the saved answer; no second write)
+    approval notice not confirmed   -> Resend   (rechecks the live head and approval)
+    Go mark not delivered           -> Resend   (rechecks the current mark and readiness)
+    Go mark may not have reached    -> Open decision  (opens it in History → Other decisions; never resends)
   ordinary decisions
 project tab ! tooltip
   coordinator line (kept)
+  "Choose Resend on the Review desk." (or Open decision)
```

A successful Resend removes its row and clears the `!` when no other warning remains. The uncertain Go row goes beyond the picked design, by the coordinator's call: a Go mark that may already have pasted must not be resent, but it still has to be visible. Slot refresh no longer drops a still-current uncertain receipt.

**Merged with docket-1ph.16 (timed-out answers).** On main every unconfirmed answer send is classed timed out, so:

- A timed-out answer also shows on the Review desk as a priority row with Resend, besides 1ph.16's Answered row; Dismiss on the Answered row removes both.
- The tab and footer keep 1ph.16's sentence for a timed-out answer ("<title>" may not have reached <terminal>). The picked "1 answer was not delivered. Choose Resend on the Review desk." shows for a refused delivery (the extra `tooltip-refused` pictures). With both kinds waiting, main's counted sentence covers them.
- The `tooltip-*` rows' main pictures are a timed-out send; the refused-send pictures are extras on the same rows.

## Try it

After installing, open a project with a failed answer notice. Hover the project tab's `!`, then open Review desk → All decisions and choose Resend. The saved answer stays in History, and the priority row goes away once it's delivered. An uncertain Go row opens its saved item instead and sends nothing.

## Evidence

Captured: 516188591a10d8e2d68710660ac005a625e655b3 9a9f5143abc7401a875fa73a1376207e6084f7ed

Captured in a private headless Sway, using a made-up "Atlas" project and a stub transport that refuses the notice, with no owner window or live Herdr.

- **Before:**
  - The desk said "Nothing is waiting on you" (count 0) with one failed answer, and the mixed desk counted 1, not 2.
  - The tooltip didn't say where to retry.
  - A slot refresh dropped an uncertain Go receipt.
- **After:** these tests failed first and pass now:
  - `failed_answer_is_a_priority_decision`: `missing Answer not delivered`;
  - the capped approval test: `missing Approval notice not confirmed`;
  - `ambiguous_until_claimed` after a slot refresh: `missing Go mark delivery not confirmed`;
  - the tooltip text check.
- **More window tests:** answer row and `!` clearing; approval Resend without a second approval; Go Resend rechecking live readiness, including a build that starts between render and click; and uncertain Go opening the saved decision without sending. The gate passed at the head.
- **Extra state:** `after-uncertain-1198-dark.png` shows the uncertain Go row with Open decision.
- **Not verified:**
  - a live Herdr delivery failure;
  - macOS;
  - a screen reader or keyboard-only retry;
  - a Go mark that was waiting before a restart. Such a record doesn't prove the delivery failed, so it isn't shown.

## Merge Danger

**Door:** two-way

**Blast Radius:** review-desk

Resend sends a notice, never another owner write, and each kind rechecks what it depends on before sending. No receipt or wire format change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
