---
id: docket-nwi.4
title: "How unblock value is measured"
type: decision
status: closed
priority: 2
parent: docket-nwi
blocked_by: ["docket-nwi.1"]
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:grilling"]
created: 2026-12-18
closed: 2026-12-18
close_reason: "Count open Go tickets waiting through blocked_by or a hold, transitively to depth 3, across projects; unblockers form one tier ordered by count; slot-wait holds are refused."
---

## For you
Decide how unblock value is measured.

## Why now
A decision on the build-slot map (docket-nwi).

## Touches
Nothing: this ticket records a decision.

## Leaves alone
Code. Decisions only.

## How to check
The answer is noted here and summarised on the map.

## Risk or cost
One session.

## Visual change
No

## Details

### Question
How should docket measure how much a waiting ticket unblocks: the number of tickets with a hold or dependency on it (direct), counted transitively, weighted by their priority, or by whether they have Go? Should cross-project waits count (e.g. a skills ticket waiting on a docket merge)? Grounded in docket-nwi.1's inventory.

## Notes
- 2026-12-18 user: Owner answer (docket-q-706a4d3edbecdd55): yes to all six. 1) A ticket counts toward another's unblock value when it is open, has Go, and waits on it through blocked_by or a hold whose wait target is that ticket; parent and child links don't count. 2) Counted transitively, depth capped at 3. 3) A plain count, no weighting. 4) Waits from other projects count. 5) Unblocker is one tier: any count of 1 or more ranks above non-unblockers, and a higher count goes first within the tier. 6) Docket refuses a hold whose reason is a slot wait, so the count can't be inflated.
