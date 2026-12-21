## Summary

Tickets: docket-4kb.19

Design: docket-4kb.19 docket-q-92244e86a48ac8ee 234fb2f7ffa0ec8dc824e3b5767bee77b6dd8773b24b9bdbbf76d905edff7945 Column

Visual change: docket-4kb.19/triage-658: narrow Timeline: the row under the pointer shows three icon buttons beside its idle time and the day strip stays fully visible; a row just moved to Backlog shows a receipt with Undo under its strip.

Visual change: docket-4kb.19/triage-1198: the same in the wide split.

Timeline row actions are your pick, "Column". You said: "not a fan of the way the actions cover up the whole background for the timeline section".

```diff
 Timeline row, under the pointer or with keyboard focus
-  three text buttons drawn over the row, covering the day strip
+  three icon buttons beside the idle time: check (Still wanted), stack (Move to Backlog), cross (Close as stale); tooltips carry the words
+  the row keeps its height; the title gives way with an ellipsis, never the strip
+  the reason, the confirmation for Close as stale, and the receipt with Undo sit under the strip
 Graph, batch actions
+  Undo uses the same receipt as Timeline, Backlog and Work approvals
 copy the ticket number (Timeline, Board, Backlog, Work approvals)
-  a text control with a reserved blank space
+  the kit's small icon button beside the number, on hover or focus, taking no room when hidden; shows "Copied" for a moment
```

What each action records is unchanged. Tooltips on these rows open over the title so they never sit on the strip (a small opt-in placement in the kit; every other button is unchanged).

## Try it

After this is installed: Tickets → Timeline, move the pointer over a row. Three icons appear at the right and the coloured strip stays visible. Click the stack icon: the row shows "Parked in Backlog" with Undo.

## Evidence

Captured: 1ac434d970db6621fd9838393bb47fb98e8b1997 d6bb86c49dda9ab2f710c6b694a569fb509f3bd2

Offscreen renders of the whole window with 33 made-up tickets; the second row is under the pointer and the fifth has just been moved to Backlog.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.19/triage-658 | ![before](https://github.com/rpmessner/docket/blob/c37e0ffcac910051fd252579bb73110befa6ac53/docket-4kb.19/triage-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c37e0ffcac910051fd252579bb73110befa6ac53/docket-4kb.19/triage-658/built-after.png?raw=true) |
| docket-4kb.19/triage-1198 | ![before](https://github.com/rpmessner/docket/blob/c37e0ffcac910051fd252579bb73110befa6ac53/docket-4kb.19/triage-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/c37e0ffcac910051fd252579bb73110befa6ac53/docket-4kb.19/triage-1198/built-after.png?raw=true) |

- The Timeline area of both after pictures matches the pictures you picked to the pixel; only the header differs (counts in the made-up data, and the icon toggle merged in pull request 241).
- Tests: the three actions do what they did, including the confirmation and reason for Close as stale; they show on hover and on focus and Tab reaches them in order; the row's bounds are the same with and without them; no pixel of the day strip is covered at 658, 1198 and the narrowest pane with a 160-character title; each Undo reverses only its own action.
- `scripts/gate.sh` exited 0 (536 window tests).

**Different from the picture you picked:** nothing in the Timeline.

**Not verified:** not tried in your real window.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Timeline triage, which moves and closes tickets: the handlers are unchanged and Close as stale still asks first. The copy-number control changes on four screens; the List keeps its own.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
