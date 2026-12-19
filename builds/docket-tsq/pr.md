## Summary

An approved ticket that is waiting on another open ticket is no longer called stalled. It is counted under the ticket it waits on, and the existing Blocked list says what that is. Two coordinators hit this on 2026-12-15: there was no way to account for such a ticket except replacing its dependency with a hold.

```diff
 approved ticket A, blocked by open ticket B
-  docket stalled        A: stalled  (and again for every ticket behind A)
+  docket stalled        A: accounted {kind: "blocked_by", ticket: "B", reason: "waiting on B, ..."}
+                        only the ticket at the front of the chain can be stalled, once
   B is in Backlog, missing, or has no Go
                         A: stalled, naming B and why      (unchanged in effect; nothing will move B)
   B is closed           A: ready                          (unchanged)

 Work approvals, Blocked list
+  "Waiting on B · title of B" for local tickets and for tickets in another project
```

The stalled count in the window drops accordingly: in the test data, seven reported stalls become the two that are real.

For agents: match `tickets[].accounted.kind == "blocked_by"` in `docket stalled --json`. No change to `docket ready --go` or to holds; `docket hold` still refuses a blocked ticket.

## Try it

After this is installed, a Go ticket with an open, approved dependency shows under Blocked on Work approvals with "Waiting on" and the blocker's ID and title, and is not in the stalled count.

## Evidence

- **Before:** the command returned `stalled` for every ticket in a blocked chain; the window had no "Waiting on" text.
  **After:** 9 command tests, 4 core tests and 1 headless window test pass, covering a chain, approval inherited from an epic, a blocker in another project, a parked or unapproved blocker (still reported), a closed blocker (ready) and a loop across two projects (reported, never silently accounted).
- The window test checks the exact list and the "Waiting on" line at 658 and 1198.
- `scripts/gate.sh` exited 0 on this branch with the integration branch merged in.

No pictures: the only thing that changes on screen is that line of text in a list that already exists. Say if you want a capture.

**Not verified:** not tried in your real window or on your own tickets. The skills side still lists such a ticket in one of its reports until sk-1zd.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

What counts as stalled, in the command and the window. A ticket hidden behind a blocker is only as visible as that blocker: if the front of a chain is wrongly treated as moving, everything behind it goes quiet with it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
