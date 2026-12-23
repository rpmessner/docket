---
id: docket-p9m.19.13
title: "A build held back by a file collision is invisible: capacity shows nothing waiting and the ticket reads unclaimed"
type: bug
status: closed
priority: 2
parent: docket-p9m.19
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-22
closed: 2026-12-22
close_reason: "Merged in #521: a build held by a file collision shows why (waiting_for_slot with held_by) instead of reading as unclaimed"
stage: "end"
---

## For you
When a build is held back because it would edit the same files as other open work, docket says why: the ticket shows 'Waiting: edits slots/reading.rs like docket-nwi.33, nwi.34 and nwi.45' instead of looking unclaimed with nothing in line.

## Why now
2026-12-22, about 18:40. docket-nwi.15 (prepared, Go) and foreman's fm-0v5.8 (Go, prepared) both sat for over 25 minutes with no grant:
- docket ready --go said unclaimed;
- docket capacity --json said free 1, granted [], next [], waiting [];
- dispatch kept sending 'recheck: unclaimed'.

Two coordinators suspected a paused project. The reason was only in ~/.local/share/docket/wait-history.jsonl, as collision events: nwi.15 with exact_overlap on crates/docket-core/src/slots/reading.rs against reviewed, unpublished nwi.33, nwi.34 and nwi.45; fm-0v5.8 with unknown_footprint against fm-0v5.10, fm-0v5.20 and fm-0v5.6. Reads without a pull roster log unavailable_roster for the same tickets.

## Touches
The capacity read's waiting list and the ready --go pickup: a collision-held job is listed with its verdict kind and blockers (source ticket and paths). The window's slot line shows the same.

## Leaves alone
The collision rules themselves; which jobs are held.

## How to check
- A fixture where a Go ticket overlaps an unpublished reviewed branch: capacity --json lists it in waiting with the verdict and blockers, and ready --go gives it a pickup that names the collision, not unclaimed.
- Unknown footprint and unavailable roster each get their own reason.

## Risk or cost
Low to medium: additive JSON fields (note them for docket-nwi.47).

## Visual change
No

## Notes
- 2026-12-22 user: 2026-12-22 coordinator t5cg: brief decision changed. A collision-held ticket keeps pickup waiting_for_slot, with an optional held_by {kind, blockers} on the pickup and the capacity waiting entry. Not a new pickup value: that would force consumer contract v2 and edits to two protected scripts/ test fixtures. Contract stays v1; held_by stays out of launcher_fields (docket-nwi.47 decides).
