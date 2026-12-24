## Summary

Tickets: docket-c9s.3
Design: docket-c9s.3 docket-q-f42b87c68d46168a 48505bb9a206ba51e3d58877342bd9fbe7431a21bc413a471c95dec33cd6a837 Compact lines
Visual change: docket-c9s.3/rows-1198-dark: Work approvals rows show epic and progress, waits and unblocks, queue and origin under the header
Visual change: docket-c9s.3/rows-658-light: the same facts at 658, wrapping long values without clipping
Visual change: docket-c9s.3/proposal-1198-dark: an open proposal keeps its full-width answers below the facts, 12 px apart
Visual change: docket-c9s.3/proposal-658-light: the same open proposal at 658

Each Work approvals row now says how the ticket fits the larger work, so you can decide without opening it.

```diff
 Work approvals row
   title · ID · Approve · Keep in Backlog       (unchanged)
+  Epic       nearest epic · N of M done, with its goal
+  Waits on   direct blockers still open
+  Unblocks   direct dependents
+  Queue      unapproved: N waiting · M free; queued: its real place
+  Origin     From <source ID> · <title> · Filed <date>   (or Filed <date>)
   open proposal: answers at full width, 12 px below the facts
```

The facts are a read-only view projection. Epic counts come from the epic graph's immediate children, and the queue from the existing ranked slot reading. A standalone ticket skips Epic, Waits on and Unblocks. Paired rows show only what the snapshot can verify. Origin names the recorded source ticket and never guesses an author.

## Try it

After installing, open Review desk → Work approvals and expand a ticket that has an epic and a blocker. You should see the Epic, Waits on, Unblocks, Queue and Origin lines above its answers.

## Evidence

Captured: d1d3a1c422bf105c9dd77117cd6b3c0012752c4c e56e2dc0847393e29c14b9796592499a2001fe77

Captured in a private headless Sway with a made-up "relay" project, at 1198 dark and 658 light. The extra states cover a standalone row and long values at both widths.

- **Before:** each new test failed on its missing rendered fact; the wrap test failed its height check with wrapping off.
- **After:** the five context tests and the existing approval, proposal, ledger, wake and paired-work tests pass (26 focused). The gate passed at the head.
- **Not verified:** live pairing; the paired rendering used the existing studio fixture.

## Merge Danger

**Door:** two-way

**Blast Radius:** work-approvals

Rows are taller. Pointer tests that assumed the old row height now scroll to their original targets. No persistence, wire format or action change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
