## Summary

Tickets: docket-ynj

Design: docket-ynj docket-q-026ec45749848dde a4e9a12c9c00e0f6f13af1d382e2ae4203b2c97c8a25440792bab9c194adad70 Expand

Visual change: docket-ynj/new-rows-658: each complete new ticket under "Needs your decision" gains a chevron before its title; rows are the same height as before.

Visual change: docket-ynj/new-rows-1198: the same in the wide window.

Visual change: docket-ynj/new-open-658: the chevron opens the ticket's whole proposal below its buttons, in place.

Visual change: docket-ynj/new-open-1198: the same in the wide window.

You can now read what you are approving without leaving Work approvals. You picked Expand from three mockups.

```diff
 Work approvals → Needs your decision → a complete new ticket
   title                    opens the ticket reader, as before
+  chevron                  opens the whole proposal under the row; click, Enter or Space
+    For you, Why now, Touches, Leaves alone, How to check, Risk or cost, Visual change
+    a bug or chore shows its three answers; no empty headings
+    a look you specified shows your quote, line breaks kept
   Approve, Keep in Backlog  do not move when the row opens
+  one row open at a time; opening another closes the first
+  stays open while the window re-reads the project
+  closes when the ticket is approved, kept or leaves the list
 an incomplete new ticket    unchanged: missing answers named, Approve withheld
```

## Try it

In Decisions → Work approvals, find a new ticket under "Needs your decision" and click the chevron before its title. The proposal opens under the row; Approve and Keep in Backlog stay where they were and the next ticket moves down. Open another row and the first closes. Tab from a title to its chevron and press Enter. If no new ticket is waiting, there is nothing to see until an agent files one.

## Evidence

Captured: 078c0b9d06777834e609e2422277984aae1012da 84d7b5053efeb86effc1fa0b599d39faa1a35aed

Offscreen renders with made-up tickets: twelve new ones above thirty approved. Before, for the open rows, is the ticket reader you reach today by clicking the title.

- I regenerated the four after pictures from the built code myself; they are byte-identical to the build's, and to the Expand mockups you picked.
- New tests failed on the base (no chevron, no keyboard focus) and pass on the branch: 17 window tests covering the full Approve and Keep hit boxes before and after opening, rows above and below, scroll position, a project re-read, the ticket leaving and returning, Undo after both actions, Tab order, three and seven answers, and quote line breaks.
- The new rows, collapsed and open, are in the row size test at both widths.
- `scripts/gate.sh` exited 0: 585 window tests passed.

**Not verified:** not tried in your real window.

## Merge Danger

**Door:** two-way

**Blast Radius:** rows

Only the new-ticket rows in Work approvals change. Approval rules, what makes a proposal complete, and the ticket reader are untouched.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
