## Summary

Tickets: docket-v2q.2

Design: Specified: the owner described the look

Remote tabs now use Local’s selection state machine, pointer handling and copy shortcuts. This covers ticket bodies, notes, document text, list rows and IDs, question cards, pull requests and steps. Dragging an ID selects it without opening the row; clicking still opens it. Remote prose stays inert rather than resolving links against the local checkout.

```diff
 machines/view (far tab)
-  plain text; one copy button
+  Local's selection state machine, pointer handling and copy shortcuts
+  reader body, notes, documents, list rows and IDs, question cards, pull requests, steps
```

Visual change: docket-v2q.2/far-reader-selection: dragging across a far ticket body highlights the words as on Local

## Try it

In the updated native docket window on my_mac, select the desktop tab, open a ticket, drag across part of its body, press Cmd-C and paste into a text editor. Only the highlighted words should appear. Drag a list ID: it should copy without opening the row. Click it normally to open it. Use Ctrl-C on Linux.

## Evidence

Captured: 8231333585d7a0eda8b82ee639f8e8f96e7611d2 f21d3244ae482c1dd64d7801c25f34d270bdca74

- Six window tests, one per far surface, failed before and pass now; each checks the exact clipboard text with Control and Command. Machine and selection tests: 36 passed.
- The far reader before and after a drag, with Local beside it; the after matches Local byte for byte.
- `scripts/gate.sh` exited 0 (637 window tests).
- Not verified: Cmd-C on a real Mac; headless tests map Command the same way.

## Merge Danger

**Door:** two-way

**Blast Radius:** far tab input

Switching machine or page clears a selection; Local-only menus and navigation stay local.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
