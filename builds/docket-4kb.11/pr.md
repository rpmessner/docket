## Summary

Tickets: docket-4kb.11

Design: docket-4kb.11 docket-q-b06602a27696825e 9f64ee18e4d1dba2c6f9c170b0f180d83ec64022331ae885c7a6d19dc168aed2 Bookends

Visual change: docket-4kb.11/reader-narrow: an opened ticket at the narrowest split: it fills the Decisions panel; number and Close pinned on top, state and actions pinned at the bottom.

Visual change: docket-4kb.11/reader-658: narrow window: the ticket replaces the view tabs and body under the Tickets / Decisions switch; only the middle scrolls.

Visual change: docket-4kb.11/reader-1198: wide split: the ticket replaces the Decisions tabs and body; a rule under the top bar turns blue once the body is scrolled.

An opened ticket is now its own surface, your pick "Bookends". You said: "sometimes it doesn't actually cover the whole sidebar so you get this mix between what the sidebar contains and the ticket and there's a header and you can scroll content and there's no real visual separation or indication so it's like content just disappears".

```diff
 opened ticket
-  the Decisions tabs (or the ticket tabs) stayed visible above it: 39 px of the pane was not the ticket
+  covers its whole pane, inside the panel's border
-  number, Close, title, state and buttons all pinned on top; body lines cut in half under them with no edge
+  top bar: number and Close (a square icon button). The title scrolls with the body
+  bottom bar: state, Move to Backlog, Approval, always in reach
+  the rule under the top bar turns blue once the body is scrolled; no line is drawn across either bar's edge
 keyboard
+  Tab reaches Close and the bottom actions (List search used to take focus back on every redraw)
+  Close or Escape returns to the same tab, scroll position and selection
```

With the title scrolled away, the number's tooltip gives the full title.

## Try it

After this is installed: click a ticket on the Board in the wide window. It fills the right-hand panel. Scroll: the top rule turns blue and the actions stay at the bottom. Press Escape: you are back where you were.

## Evidence

Captured: 2fd6f308348f421de606d9f0131b70f93299d91e b3ce89f5c6d21aa2788aabc19589dc18a3374442

Offscreen renders of the whole window with a made-up ticket: a 120-character title, six blockers, twelve documents and a long body. Below the table, the same windows scrolled.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.11/reader-narrow | ![before](https://github.com/rpmessner/docket/blob/92344ce360eb8ba6e544456ec8f10d888be3dd1d/docket-4kb.11/reader-narrow/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/92344ce360eb8ba6e544456ec8f10d888be3dd1d/docket-4kb.11/reader-narrow/built-after.png?raw=true) |
| docket-4kb.11/reader-658 | ![before](https://github.com/rpmessner/docket/blob/92344ce360eb8ba6e544456ec8f10d888be3dd1d/docket-4kb.11/reader-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/92344ce360eb8ba6e544456ec8f10d888be3dd1d/docket-4kb.11/reader-658/built-after.png?raw=true) |
| docket-4kb.11/reader-1198 | ![before](https://github.com/rpmessner/docket/blob/92344ce360eb8ba6e544456ec8f10d888be3dd1d/docket-4kb.11/reader-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/92344ce360eb8ba6e544456ec8f10d888be3dd1d/docket-4kb.11/reader-1198/built-after.png?raw=true) |

Scrolled halfway, the same three windows:

reader-narrow: ![scrolled](https://github.com/rpmessner/docket/blob/92344ce360eb8ba6e544456ec8f10d888be3dd1d/docket-4kb.11/reader-narrow/built-after-scrolled.png?raw=true)

reader-658: ![scrolled](https://github.com/rpmessner/docket/blob/92344ce360eb8ba6e544456ec8f10d888be3dd1d/docket-4kb.11/reader-658/built-after-scrolled.png?raw=true)

reader-1198: ![scrolled](https://github.com/rpmessner/docket/blob/92344ce360eb8ba6e544456ec8f10d888be3dd1d/docket-4kb.11/reader-1198/built-after-scrolled.png?raw=true)


- Tests: at the narrowest split, 658 and 1198, on both sides, the reader's bounds equal its pane's inner bounds; no body text crosses either bar; Tab reaches Close with the List beside it, and List typing and arrows are unchanged with no ticket open; Close returns to the same place from the Board, List, Graph, Timeline, Backlog, Work approvals and a question's ticket link.
- `scripts/gate.sh` exited 0 (513 window tests).

**Different from the picture you picked:** the window's panels, merged since the mockup, frame everything; Close is the kit's square icon with a tooltip, where the mockup had the word; the Approval menu opens upward from the bottom bar. The bars, rule colours, and the grouping of number, state and actions match.

**Not verified:** not tried in your real window.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Where an opened ticket is drawn and how keyboard focus moves while it is open. One small change in the window's key handling (reader_keys); the viewers build changes the same function for documents and will merge this first.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
