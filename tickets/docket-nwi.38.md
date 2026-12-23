---
id: docket-nwi.38
title: "Gates wait in no order on a busy machine: a late gate takes the slot and an early one times out queued"
type: bug
status: closed
priority: 1
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-22
close_reason: "Merged in #529"
stage: "end"
---

## For you
Gates on a busy machine run in the order they were started, so a build that has waited half an hour is not passed by one that started five minutes ago, and none times out while still queued.

## Why now
2026-12-21, load 24 to 31 on 16 cores with ten builds across three projects: `scripts/gate_slot.py` allows only slot 0 while the one-minute load is at or above the CPU count, and waiters poll for it with no order. docket-xg4.46's final gate timed out once after 1,800 seconds without starting, then waited over 30 minutes again while docket-7h9's gate, started 24 minutes later, took the slot. Four docket gates were queued at once.

## Touches
`scripts/gate_slot.py` (protected path): first come, first served among waiters; a waiter prints its place. Whether queue time should count against the gate's own timeout in `closeout.py gate` belongs to the skills repo; report it there.

## Leaves alone
How many slots exist and the load rule that opens the higher ones.

## How to check
A test with three waiters started in order on one slot: they run in that order. A waiter that exits while queued does not block those behind it.

## Risk or cost
Small; a stale queue entry must never block the line.

## Visual change
No

## Notes
- 2026-12-21 user: Coordinator 2026-12-21 16:26: eight docket gates queued at once (nwi.30, nwi.35, nwi.40, nwi.42, xg4.46, ys4, 2tn, e7x.4), load 28 on 16 cores so one gate slot is usable; e7x.4 holds it (44 min). docket-nwi.30's gate t5x5 timed out after 3300 s entirely queued, with no checks run, and restarted at the back with no order kept, while later arrivals can take the slot first. Unordered waiting turns one busy hour into starvation for whichever build is unlucky.
- 2026-12-22 user: [instruction b57a92932e30] Owner (2026-12-22, owner-chat) asked what happened to this ticket; the window shows it Stalled, "No coordinator handoff recorded". Pickup is turn_ended: the build finished its turn about 18 hours ago and no coordinator step followed (it was not one of the builds stopped or resumed for the 2026-12-21 pause, so the pause gives no reason to leave it). Terminal t634 is live, pi done. Last record: gate fail at 2026-12-21T23:27Z (builds/docket-nwi.38/gate-fail-1.log). Read the terminal and report, then send the fix round or review it.
- 2026-12-22 user: [instruction b57a92932e30 acting] coordinator t5cg reading t634 and the gate failure
- 2026-12-22 user: [instruction b57a92932e30 done] report at 7e6188d9 reviewed and accepted; queued for publish
