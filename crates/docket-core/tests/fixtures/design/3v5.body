## Summary

Tickets: docket-3v5

Design: docket-3v5 docket-q-c00ecc3fd8c9bf46 4a7fe0b72f73fc65812548a416daf2d4270f235ec38eff1b99edbf4a8e9d2220 Sign beside the state

Visual change: docket-3v5/narrow3: narrow List: the approval note no longer runs over the next row; approved tickets show a green circle-check in its own column left of the state, and the state, priority and dates line up on every row.

Visual change: docket-3v5/wide3: the same, wide.

The List stops drawing text over text. You reported "this page doesn't format correctly, the list view on the left"; this builds your pick, "Sign beside the state".

```diff
 a List row (two lines, one height)
-  third line "Approved" / "Approved via docket-lqi", drawn over the next row's title
+  a green circle-check in a narrow column just left of the state; empty when not approved
+  point at it: "Approved" or "Approved via docket-lqi", shown to the left of the sign
+  an "Approved" legend beside the ticket count
-  priority as wide as its text, so the state word started at a different place on P1 and P2 rows
+  priority in a fixed slot: state, priority and dates start at the same place on every row
 the parent's number and "Copy number" (added by the last change)
-  reserved about 160 px on every row that has a parent epic, even while hidden
+  take no space while hidden
+  appear when you point at the epic name: the ticket's own number stays, the epic name becomes its number and "Copy number"
+  (at the narrowest pane width they take the whole second line while shown)
```

## Try it

After this is installed: Tickets → List. No row has a third line. Approved tickets have a green check before Ready/Blocked/Building; point at one to read how it was approved. Point at an epic name on a row's second line: the epic's number and Copy number appear in its place.

## Evidence

Captured: 79efb64868cffbc20651bf92ee64df5141b16d8d d14697a9525d0b0e71d9d2018781d8930af5a1b5

Offscreen renders of the whole window with twenty made-up tickets, including a 160-character title and the longest ticket number in use. "Before" is the current build: the overlap, and the shifted columns on rows with a parent.

| Change | Before | After |
| --- | --- | --- |
| docket-3v5/narrow3 | ![before](https://github.com/rpmessner/docket/blob/3c84c93bb66feae46cc43eaea6758efc9b262854/docket-3v5/narrow3/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/3c84c93bb66feae46cc43eaea6758efc9b262854/docket-3v5/narrow3/built-after.png?raw=true) |
| docket-3v5/wide3 | ![before](https://github.com/rpmessner/docket/blob/3c84c93bb66feae46cc43eaea6758efc9b262854/docket-3v5/wide3/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/3c84c93bb66feae46cc43eaea6758efc9b262854/docket-3v5/wide3/built-after.png?raw=true) |

- The List area of both after pictures matches the pictures you picked pixel for pixel.
- Permanent tests at 548, 658 and 1198 measure every text run in the rows: each stays inside its row, ends at least 8 px before the next column, and shortened text ends in "…" inside its own cell. They also check where the sign appears, its tooltip's position (never over state, priority or dates), that the ticket's own number stays visible during the parent reveal, clicking, copying, filtering and sorting.
- `scripts/gate.sh` exited 0.

**Different from the picture you picked:** nothing in the resting List. The tooltip and the parent reveal are not in the pictures (they appear on pointing); while shown, the tooltip covers the end of that row's title.

**Not verified:** not tried in your real window. Board, Backlog and Work approvals still reserve about 123 px for the hidden Copy number control; this change fixes only the List.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

List rows, and the shared number-and-copy control gains a second mode used only by the List.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
