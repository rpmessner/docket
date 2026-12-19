## Summary

Tickets: docket-y88

Design: docket-y88 docket-q-89c27a7be9404517 a9ce0a64b84563d32c555e16be7736c51ea5a6a30b12092d51b36399f1589328 Inbox

Visual change: docket-y88/inbox-658: narrow window: a new first Decisions tab, Inbox, with an unread count; a list of message titles above the open message, which quotes your question over the answer.

Visual change: docket-y88/inbox-1198: the same in the wide split.

Visual change: docket-y88/inbox-saved-658: narrow window, the Saved view with one saved message open and "Move to inbox".

Visual change: docket-y88/inbox-saved-1198: the same in the wide split.

An inbox for what agents tell you, your pick "Inbox". You said: "maybe we can have like an inbox or something that lets you read answers from agents and dismiss them or save them".

```diff
 new record: a message from an agent to you
+  docket message new --from NAME [--ticket ID] [--asked "your words"] --title T (--body T | --body-file PATH|-) [--evidence REF]...
+  docket message ls, docket message show (neither marks anything read)
+  one Markdown file per message under the repository's shared git directory, so every worktree sees the same inbox
 states (one declared state machine, only you change them)
+  Unread -> Read (you open it)   Read -> Unread (Mark unread)
+  Read -> Saved (Save)           Saved -> Read (Move to inbox)
+  Read or Saved -> Dismissed     Dismissed -> where it came from (Restore, Undo)
+  Dismissed for 30 days -> deleted
 Decisions
+  Inbox is the first tab; its badge counts unread only
+  Inbox / Saved / Dismissed views; titles above, the open message below
+  your own question quoted above the answer; Markdown tables and code; evidence as links
```

A message never asks for a decision and never blocks work: nothing here touches holds, approvals, the stalled count or the footer. Questions stays the tab the window opens on. An agent cannot change a message's state, only file one.

Until agents are told to use it, the inbox stays empty; the dispatch skill needs a line saying when to file a message, which I will pass to the skills coordinator once this is merged.

## Try it

After this is installed I will file one real message answering your question about Your steps and Waiting on you. Open Decisions → Inbox: the badge shows 1; reading the list does not clear it; open the message and it does. Save it, find it under Saved, Dismiss it, then Restore it from Dismissed: it returns to Saved.

## Evidence

Captured: 8533c851024786a8c970c81e136193712d4df854 016d347731882671f74854786d634e1b8e42a319

Offscreen renders of the whole window with thirty made-up messages from four made-up agents, five unread and three saved.

| Change | Before | After |
| --- | --- | --- |
| docket-y88/inbox-658 | ![before](https://github.com/rpmessner/docket/blob/b9be28870a9234ffbf1aea6bdc01376197d214da/docket-y88/inbox-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b9be28870a9234ffbf1aea6bdc01376197d214da/docket-y88/inbox-658/built-after.png?raw=true) |
| docket-y88/inbox-1198 | ![before](https://github.com/rpmessner/docket/blob/b9be28870a9234ffbf1aea6bdc01376197d214da/docket-y88/inbox-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b9be28870a9234ffbf1aea6bdc01376197d214da/docket-y88/inbox-1198/built-after.png?raw=true) |
| docket-y88/inbox-saved-658 | ![before](https://github.com/rpmessner/docket/blob/b9be28870a9234ffbf1aea6bdc01376197d214da/docket-y88/inbox-saved-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b9be28870a9234ffbf1aea6bdc01376197d214da/docket-y88/inbox-saved-658/built-after.png?raw=true) |
| docket-y88/inbox-saved-1198 | ![before](https://github.com/rpmessner/docket/blob/b9be28870a9234ffbf1aea6bdc01376197d214da/docket-y88/inbox-saved-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b9be28870a9234ffbf1aea6bdc01376197d214da/docket-y88/inbox-saved-1198/built-after.png?raw=true) |

- Core tests: all 50 state and event pairs against an independent table, including every refusal; an agent role is refused every state change; Restore returns to Read or Saved, whichever it left; expiry with injected dates; the file round-trips; a linked worktree sees the same messages; eight filings at once from two checkouts give eight distinct unread records; a corrupt file is reported, not dropped.
- Window tests: the badge counts unread only; scanning does not mark read, opening does; Save, Dismiss, Undo, Restore, Move to inbox, Mark unread; a thirty-line answer with a table scrolls inside the reader and the list and actions stay put; Tab, arrows, Enter, Escape; 658, 1198 and the narrowest pane with a 160-character title.
- `scripts/gate.sh` exited 0 (565 window tests).

**Different from the picture you picked:**
- Tables in a message are a plain ruled grid, and the code line is plain monospace, because messages use the same Markdown renderer as tickets and documents. The picture had a shaded table with a tinted header and a teal code line with a prompt glyph.
- Evidence shows the real reference (for example `docs/specs/docket.md`) as an underlined link; the picture had a document icon and an invented label.
- "Mark unread" is a small kit button, where the picture had bare blue text.
- The top bar, footer and tab icon merged since the mockup appear in every picture.

**Not verified:** not tried in your real window; no agent has filed a real message yet; the 30-day deletion was tested with injected dates, not by waiting.

## Merge Danger

**Door:** two-way for the tab; the record format is new and small. Messages already filed would need a migration if the format changed later.

**Blast Radius:** medium

A new record, a new command and a new first tab in Decisions. The tab order of Decisions changes (Inbox comes first), which moved keyboard order for the other tabs; the existing tab-order tests were updated and pass with the footer and step-card changes merged today. `docket pull show` and `docket guard paths` output are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
