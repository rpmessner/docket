## Summary

Tickets: docket-wjy

Design: docket-wjy docket-q-37262d5465bd3c7c 36a0e8230394f87710b461b247203e6852b00463108c53e1e4264e529062cac0 Grouped

Step results that couldn't be delivered piled up in Your steps as red "Done · Failed" lines with no way out (five on work_mac). Now they collect in one group you can act on, and every delivery records where it went, once.

```diff
 complete a step
-  window sends the result; a failure stays as an in-memory line
+  claim one delivery per repo + step in the shared store, under lock
+  send to the current coordinator (initiative, then repo); record the address used
+  Sending / Retrying: no actions · Delivery uncertain: shown, never retried
 Your steps
-  one red line per failure
+  "N results not delivered" group; expand one for Resend (re-checks the route) or Clear
+  group disappears when empty; Clear keeps the completed step in history
```

Visual change: docket-wjy/failed-658: five undelivered results as one group at 658 px
Visual change: docket-wjy/failed-1198: five undelivered results as one group at 1198 px
Visual change: docket-wjy/resent-658: after Resend, the result names the coordinator it reached, at 658 px
Visual change: docket-wjy/resent-1198: after Resend, the result names the coordinator it reached, at 1198 px
Visual change: docket-wjy/cleared-1198: after Clear, the group shrinks and the step stays in history, at 1198 px
Visual change: docket-wjy/replacement-658: a result delivered to the current coordinator after the asker exited, at 658 px
Visual change: docket-wjy/replacement-1198: a result delivered to the current coordinator after the asker exited, at 1198 px

## Evidence

Captured: 2747bdf2ef757d830c0b09b307c295a5347b7af2 309debf49ecdc648060dedce496f563fa2947b31

- Captures are made-up data; before is today's pile-up. Afters match the picked pictures with zero differing pixels.
- **Before:** two senders pasted the same result twice; after a restart Resend failed; the offline window lost the group. **After:** one paste across two senders, a restart and another window's Clear; core and window tests cover concurrent destinations, interrupted and uncertain sends.
- `scripts/gate.sh` exited 0 on the merged tip (core 103, window 651 passed).
- Old failed lines held only in a window's memory may not survive an install; they aren't reconstructed.

## Merge Danger

**Door:** two-way

**Blast Radius:** step delivery

🤖 Generated with [Claude Code](https://claude.com/claude-code)
