## Summary

Tickets: docket-4kb.9

Design: docket-4kb.9 docket-q-e7c9732edd45ff53 85e3dc7cf8851c790ef9b9809a5b4787032d22bff2560eea68fea0c6aa67754f Grouped with buttons

Visual change: docket-4kb.9/backlog-658: narrow Backlog tab: every Backlog ticket, "New, not decided" with Approve and Keep in Backlog on each row and "Approve epic + 8" on the epic, then "Kept in Backlog".

Visual change: docket-4kb.9/backlog-1198: the same in the wide split.

The Backlog tab lists every Backlog ticket and lets you act on them. You reported: "the backlog tab for docket is completely empty … that's not right … there's no way to act on them right now; we need a way to act on them". This builds your pick, "Grouped with buttons".

```diff
 Backlog tab
-  only tickets you had already chosen to keep; nine new ones were invisible
+  every Backlog ticket; the tab's count includes them
+  "New, not decided": Approve and Keep in Backlog on each row
+  an epic's button reads "Approve epic + N": approves the epic and its N new children in one step, with one Undo
+  "Kept in Backlog": Approve and Close as stale
 Work approvals
   still lists the same new tickets, with the same buttons and the same action behind them
```

"Approve epic + N" needed a new action in the core: until now approving an epic reopened only the epic. It approves the epic and the new, undecided children together, or nothing; children you kept or that fail the approval checks stay behind and the row says how many. Undo reverses exactly that set, and is refused if the set changed in the meantime. Approving one child still approves only that child.

## Try it

After this is installed: Tickets → Backlog. New tickets are at the top with their buttons. On a new epic press "Approve epic + N", then Undo.

## Evidence

Captured: 54801811124c59f3cb0c927a8e9f59c67fc37d3b cd2497a84c195ad6d011595b7f71e628577c4b6e

Offscreen renders of the whole window with eleven made-up tickets: an epic and eight children not decided, two kept.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.9/backlog-658 | ![before](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.9/backlog-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.9/backlog-658/built-after.png?raw=true) |
| docket-4kb.9/backlog-1198 | ![before](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.9/backlog-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.9/backlog-1198/built-after.png?raw=true) |

- The after pictures are identical to the pictures you picked.
- Tests: with nine new and two kept tickets the tab shows eleven and says eleven; Approve on a child; "Approve epic + 8" with an empty set, all kept, mixed, a set changed underneath, and Undo after a child was decided separately; Keep in Backlog moves the row; Work approvals shows the same nine; under All projects each row and Undo acts on its own project even when two projects share a ticket number. No agent path reaches the new action without the owner role.
- A measuring test at the narrowest pane, 658 and 1198 with 160-character titles: nothing crosses its row or enters the button column.
- `scripts/gate.sh` exited 0.

**Different from the picture you picked:** nothing.

**Not verified:** not tried in your real window.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

A new approval action (an epic with its new children) used by the Backlog tab and Work approvals. It records your approvals, so a fault would approve or leave out the wrong tickets; the set is tested exhaustively and Undo reverses it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
