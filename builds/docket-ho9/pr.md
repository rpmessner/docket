## Summary

Tickets: docket-ho9

Design: docket-ho9 docket-q-724c37e4c9411e06 aa3f7bcba7429149ff83cc391ef3de564c6fc596979892390b02fbd978cbbcd3 Menu, numbers on hover, Approved stays below

Visual change: docket-ho9/reader-658: narrow: the ticket reader shows its state with the green sign and an "Approval" menu (open here: Remove Go, Move to Backlog) in place of the "Withdraw approval" button.

Visual change: docket-ho9/reader-1198: the same in the wide split, the menu floating over the reader.

Visual change: docket-ho9/numbers-658: narrow Board: pointing at an epic tile shows its number and "Copy number".

Visual change: docket-ho9/numbers-1198: the same, wide.

Visual change: docket-ho9/approved-658: narrow Work approvals: an "Approved 7 · Show" line stays at the top of the pane.

Visual change: docket-ho9/approved-1198: the same, wide.

From anything that names a ticket you can now reach the action on it. A step card asked you to move a ticket to Backlog and you could not find how: "i see no button that says 'move to backlog'". This builds the set you picked.

```diff
 a ticket link on a step card, or on a question card (also under All projects)
-  opens a read-only preview with no actions
+  opens the ticket reader; Close returns to where you were
 the ticket reader's header
-  "Withdraw approval" or "Approve", with no lock during a build and no Undo
+  the state with its sign (Approved, Approved through epic X, Not decided, parked)
+  one "Approval" menu with the actions that apply:
+    approved          Remove Go, Move to Backlog
+    through an epic   Approve separately, Move to Backlog
+    not decided       Approve, Move to Backlog
+    parked            Approve
+  greyed with the reason while a build is running or its state is unknown
+  same checks, lock and Undo as the buttons on Work approvals and Backlog
 listings that named a ticket or epic without its number
+  point at it or select it: the number appears with "Copy number"
+  (Board epic tiles and headings, parent epic names, question and pull request summaries, step history)
 Work approvals
+  "Approved N · Show" stays at the top and jumps to the Approved list (which stays at the bottom)
```

## Try it

After this is installed, with the docket project selected: Decisions → Your steps, click the ticket number on a step card. The reader opens; press Approval. For an approved ticket you see Remove Go and Move to Backlog. Escape closes the menu without doing anything; Close returns to Your steps. Pressing an action acts on the real ticket, and offers Undo.

## Evidence

Captured: 3b661f4a68712a1a4203917d413e2d1c026f909b 09c9ec0cd46d23d5dbb032bbb6150fb0a0f8b2ab

Offscreen renders of the whole window with made-up tickets.

| Change | Before | After |
| --- | --- | --- |
| docket-ho9/reader-658 | ![before](https://github.com/rpmessner/docket/blob/497fd59bbd2b3aca7b7e6f585596da90064067e7/docket-ho9/reader-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/497fd59bbd2b3aca7b7e6f585596da90064067e7/docket-ho9/reader-658/built-after.png?raw=true) |
| docket-ho9/reader-1198 | ![before](https://github.com/rpmessner/docket/blob/497fd59bbd2b3aca7b7e6f585596da90064067e7/docket-ho9/reader-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/497fd59bbd2b3aca7b7e6f585596da90064067e7/docket-ho9/reader-1198/built-after.png?raw=true) |
| docket-ho9/numbers-658 | ![before](https://github.com/rpmessner/docket/blob/497fd59bbd2b3aca7b7e6f585596da90064067e7/docket-ho9/numbers-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/497fd59bbd2b3aca7b7e6f585596da90064067e7/docket-ho9/numbers-658/built-after.png?raw=true) |
| docket-ho9/numbers-1198 | ![before](https://github.com/rpmessner/docket/blob/497fd59bbd2b3aca7b7e6f585596da90064067e7/docket-ho9/numbers-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/497fd59bbd2b3aca7b7e6f585596da90064067e7/docket-ho9/numbers-1198/built-after.png?raw=true) |
| docket-ho9/approved-658 | ![before](https://github.com/rpmessner/docket/blob/497fd59bbd2b3aca7b7e6f585596da90064067e7/docket-ho9/approved-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/497fd59bbd2b3aca7b7e6f585596da90064067e7/docket-ho9/approved-658/built-after.png?raw=true) |
| docket-ho9/approved-1198 | ![before](https://github.com/rpmessner/docket/blob/497fd59bbd2b3aca7b7e6f585596da90064067e7/docket-ho9/approved-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/497fd59bbd2b3aca7b7e6f585596da90064067e7/docket-ho9/approved-1198/built-after.png?raw=true) |

- Your exact case is a test: a directly approved ticket with an open step that waits on you. With its project selected it is in the Approved list and Move to Backlog works, there and through step card → reader → Approval.
- Tests cover each state's menu, the lock, Undo, click and keyboard use, links from plain and multi-action steps and from question cards under All projects (two projects with the same ticket number: only the right one changes), copying, and the pinned line at both widths.
- `scripts/gate.sh` exited 0.

**No Undo for two actions:** "Approve separately" and approving an epic that holds work keep the path they had, which has no Undo. Giving them one means changing the core and is not in this change.

**Different from the pictures you picked:** whole windows with one state each instead of annotated sheets; the pictures show an approved ticket, the other states are covered by tests. "Copy number" is a bordered word, not an icon. Space for the number is reserved so rows do not jump when it appears.

**Not verified:** not tried in your real window, and nothing was copied to your real clipboard. Three things have no test of their own: copy on Graph's "Back to" and "Needs" lines, the narrow Board card variants, and the menu being absent on closed tickets.

**Not fixed here:** with All projects selected, Decisions still has no Your steps or Work approvals tab and does not say so; that is docket-7vd's subject and is the likely reason you could not find the button. The long title in the wide reader is cut after three lines without "…", as before this change.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

The ticket reader's approval controls are replaced, links from step and question cards go somewhere new, and several listings gain a hover state.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
