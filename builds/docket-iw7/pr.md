## Summary

Tickets: docket-iw7
Design: None: nothing a user sees changes.

**Chat about this** said "Could not focus the chat. Open Herdr and try again." although the chat had started. A fresh terminal isn't focusable for roughly 100-550 ms until Herdr adopts it, and the window made a single focus call inside that gap.

```diff
 issue_chat::focus   (background thread)
-  herdr-app do agent.focus --terminal ADDR        once; exit 1 -> error
+  focus_until(wait 5s, pause 200ms, attempt)
+    Focused     -> done
+    NotAdopted  (exit 1, "no running terminal") -> pause, try again until 5s
+    Failed      -> same error text at once
```

## Try it

Click **Chat about this** on a ticket. The chat terminal opens and gets focus, with no error under the button.

## Evidence

- Real Herdr, before the fix: three fresh scratch terminals took 116, 447 and 533 ms (1, 4 and 5 tries) before focus succeeded; an immediate focus returned exit 1, "no running terminal". All probe terminals were stopped afterwards.
- `focus_waits_for_a_fresh_terminal_to_be_adopted`, `focus_gives_up_after_the_bounded_wait`, `focus_does_not_retry_a_real_failure`: the policy at its own seam, failing first.
- `input_tests::chat::issue_chat`: the Herdr stub refuses the first focus, then succeeds; the window shows the chat, not the error. With the retry disabled the test fails with the old error beside "Retry chat".
- Not checked by pressing the button in the real window after the fix.
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** Chat about this

If Herdr itself is closed and also exits 1, the error now appears after up to about 5 seconds instead of at once; "Starting chat…" shows meanwhile.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
