## Summary

Tickets: docket-yqz

The README's guide to the window is brought up to date after the look pass (docket-4kb) and the Inbox. Every control, tab and key it names was checked against the code; the build's report lists each statement with the file and lines that support it.

```diff
 README.md (only file changed; 116 lines added, 74 removed)
+  Inbox: first Decisions tab; open marks read, Mark unread, Save, Dismiss, Restore within 30 days
+  `docket message new | ls | show`, and when an agent sends a message instead of a question or step
-  "Focus tickets" text button
+  the Hide decisions / Show decisions sidebar icon and its count
-  drag the divider (it lights up)
+  drag the gap: cursor only; F6 shows the frame, Left and Right move it 10 px, Escape cancels, double-click resets
-  a "Stalled" section
+  the footer's "N stalled" is a tooltip pointing at Work approvals → Stuck
-  Work approvals headings New, Finished epics, Awaiting approval, Blocked
+  "Needs your decision", then Approved with Waiting on you, Stuck and In hand
-  pull requests oldest first
+  the ones you can approve first, then other actions, then waiting
   also corrected: Board lanes and filters, Graph jump and zoom controls, Timeline row actions by hover or Tab,
   Backlog contents, button labels (Approve on Local, Send back, Remove Go), the Projects picker and badges
```

## Evidence

Nothing to try: documentation only.


Captured: c97e4ad283d778c0daca5cf33da11e0f904546dd c7fcbb1499c8721b04e125ce266f778710934a9d

- **Before:** the README did not mention the Inbox and still named controls removed by the look pass (Focus tickets, the Stalled section, four Work approvals headings).
- **After:** 26 groups of statements checked, each against named source lines; the table is in the build report.
- `scripts/gate.sh` exited 0.

**Not verified:** checked against the code and tests, not by clicking through your real window.

**Found and left alone:** `docs/specs/docket.md`, `docs/specs/work-approval.md` and `docs/specs/pull-approval.md` still describe the old Backlog order, approval headings, Stalled section and pull request order. Filed separately.

## Merge Danger

**Door:** two-way

**Blast Radius:** docs

🤖 Generated with [Claude Code](https://claude.com/claude-code)
