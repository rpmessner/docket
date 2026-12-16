## Summary

Tickets: docket-79v.3

Coordinators stop being woken by two notices that need nothing. You chose this cut in the process check (question docket-q-b7a29bbe65677737): one notice per state the coordinator must act on.

```diff
 notices docket sends to a coordinator's terminal
-  "needs your decision in Go: ID"   sent to every coordinator, including the one that just filed the ticket
+  not sent to the terminal that filed it; any other coordinator still gets it
-  "REPO #N is merged."               sent even to the coordinator that ran the merge
+  not sent when that coordinator holds the pull request's ticket waiting on that pull request
   unchanged: ready, Approved, question answers, step results, sent back, triage, closed without merge
```

**How it knows.** Tickets do not record which terminal filed them. Docket now keeps a small local note of that (in the repository's git folder, never committed), used once for this filter and then deleted. Nobody records who ran a merge either; the stand-in is the ticket's hold: if this coordinator holds the ticket waiting on exactly that pull request, the merge is presumed its own. When the note or the hold is missing, unreadable or ambiguous, the notice is sent as before.

Nothing you see in the window changes, and docket behaves the same without Herdr.

## Try it

After this is installed there is nothing to click: I should stop receiving "needs your decision" for tickets I file and "is merged" for merges I run. I will tell you if either still arrives.

## Evidence


Captured: c97e4ad283d778c0daca5cf33da11e0f904546dd fb52c2110948c4c4719663de4cdebee2d92226b9

No pictures: terminal notices only.

- **Before**, new tests on the unchanged code: a terminal that filed a ticket was sent "needs your decision in Go"; a coordinator holding the ticket was sent "is merged". **After:** neither is sent; 7 focused tests pass.
- Also tested: a different coordinator still receives both; `ready` still arrives after approval; a corrupt note still notifies; a merge of a pull request held by someone else, or with a different address, still notifies; without Herdr no notes are written.
- The build's report lists all twelve notices docket sends, with trigger and receiver; only these two changed.
- `scripts/gate.sh` exited 0 (580 window tests).

**Not verified:** no real Herdr delivery or real merge was exercised; fake tools only.

**Known limit:** if someone else merges a pull request while I still hold its ticket on it, I am not told. The stale-hold check at the end of my turn catches that later.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

A wrongly skipped notice costs a delay until the next check; a wrongly sent one is what happens today.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
