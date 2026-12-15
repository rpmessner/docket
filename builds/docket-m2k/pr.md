## Summary

Tickets: docket-m2k

An approved ticket whose pull request is open and waiting for you no longer shows up as work nobody has picked up, and no longer holds a build slot. Before, such a ticket had no running build, so `docket ready --go` called it unclaimed, the stop check told the coordinator to launch it again, and it stood in line for a slot ahead of real work.

```diff
 docket ready --go --json, per approved ticket
   pickup: unclaimed | building | held | waiting_on_you | ...
+  pickup: in_review     open pull request for the ticket, no build running: do not launch
+  pulls_checked: true only when the pull request list was actually read

 docket capacity --json
+  excluded.in_review: N
-  a ticket in review takes the next free slot
+  a ticket in review is skipped; the next ticket moves up

 docket ready --go --unclaimed
-  lists tickets in review
+  leaves them out
```

If the pull request list cannot be read, nothing is hidden: the ticket stays `unclaimed`, as before.

## Evidence

- **Before:** a ticket with an open pull request and no terminal reported `unclaimed`; with one slot, the ticket behind it reported `waiting_for_slot`.
  **After:** it reports `in_review` in `ready`, `capacity` and `stalled` alike, and the ticket behind it gets the slot. A closed or merged pull request, an unreadable list and a malformed reply are covered with a fake `gh`.
- `scripts/gate.sh` exits 0 at this head.

Nothing to try by hand: no window change. The skills coordinator has the JSON changes and is checking its scripts against them.

**Not verified:** against live GitHub; the skills scripts that read this JSON have not been run against this build yet.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Scripts that read `pickup` see a new value. Eligible command-line reads can now make one bounded `gh` call (up to 12 seconds when GitHub is slow).

🤖 Generated with [Claude Code](https://claude.com/claude-code)
