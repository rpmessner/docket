## Summary

Tickets: docket-c9s.4
Design: docket-c9s.4 docket-q-5299d929a1b8f873 684e74a8aa163f26d94ece5f6793ddbdf94131d1fa28f5f00ac72c92cab32b5c Card shortcut
Visual change: docket-c9s.4/building-dark: a Board card with a live local build gets a terminal button; a remote build shows "Runs on <machine>" and sits in Building
Visual change: docket-c9s.4/building-light: the same at 658 light
Visual change: docket-c9s.4/ended-dark: a card whose build ended says "This build ended." instead of the button
Visual change: docket-c9s.4/ended-light: the same at 658 light
Visual change: docket-c9s.4/graph-dark: Graph cards carry the same button or machine name
Visual change: docket-c9s.4/approvals-light: Work approvals rows carry the same button or machine name

A ticket card can take you straight to its running build. The terminal button on Board, Graph and Work approvals cards focuses that build's Herdr session, without opening the reader.

```diff
 ticket card (Board, readable Graph, Work approvals)
+  live local build      -> [terminal] button -> agent.focus on that terminal
+                           (checks the painted terminal and its ticket label first)
+  build ended           -> "This build ended."
+  known remote build    -> "Runs on <machine>", and the card counts in the Building lane
 routing, slot counts, capacity footer   (unchanged: local builds only)
```

The press only reads and focuses; it can't launch a build. Keyboard reach to the button isn't done yet: docket-c9s.9 follows.

## Try it

After installing, open Board on a ticket with a live build and click its terminal icon at the right of the card. Herdr focuses that session, and docket doesn't open the reader. Try it in Work approvals and on the Graph at 100% zoom too. A build on another machine shows the machine's name instead of a button.

## Evidence

Captured: 679b574191c8939b34a607dca786712578865c73 0090c626651579bd00c2981eee6ca50f205c3935

Captured in a private headless Sway with a made-up "Atlas" project, at 1198 dark and 658 light.

- **Before:** the Board click issued no focus call. A remote build didn't count in Building.
- **After:**
  - The merged window sends exactly `agent.focus --terminal t7` from all three surfaces, without opening the reader.
  - A stale click shows "This build ended." and sends nothing.
  - Offline Board and compact Graph show no button.
  - Running, granted and waiting totals stay local while the Building lane changes.
  - The gate passed at the head.
- **Not verified:**
  - Tab reach to the button: one scoped attempt failed on the Graph and was reverted, so docket-c9s.9 follows.
  - Focus against a real desktop; a fake Herdr was used.

## Merge Danger

**Door:** two-way

**Blast Radius:** ticket-cards

Remote builds now appear in the card-facing Building lane, but stay out of all slot and routing counts.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
