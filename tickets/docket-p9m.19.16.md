---
id: docket-p9m.19.16
title: "A ticket rebuilt after an earlier build is ranked as a finishing job with that build's footprint, so its new start is never granted"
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
close_reason: "Merged in #523: a ticket rebuilt after an earlier build is ranked as a new start, so it is granted like any new build"
stage: "end"
---

## For you
When a ticket gets a fresh build after an earlier one was retired or abandoned, docket ranks it as a new start with its own footprint, so it gets a grant like any other new build.

## Why now
2026-12-22, two tickets stuck with free slots:
- foreman fm-0v5.8: the earlier build was retired with --keep. The new build is prepared (worktree on feat/fm-0v5.8-relay-answers at f64a809, no commits). launch.py asks for job new and gets 'no slot granted for new'. The wait history ranks it as job fix_round, with verdict unknown_footprint, candidate true and blockers [], alternating with unavailable_roster (missing pull_roster). go-state --grants shows waiting_for_slot null.
- docket-nwi.15: an earlier build (abandoned 2026-12-21, branches wip/docket-nwi.15-slot-model and feat/docket-nwi.15-slot-proof) existed. The new worktree is clean at its base. It ranks as job resume, with an incomplete footprint of 8 paths from the old work (verdict exact_overlap).

In collision.rs evaluate(), an incomplete candidate footprint always yields UnknownFootprint, even with no blockers. So the candidate's own stale footprint blocks it, and the job kind doesn't match what the launcher redeems.

## Touches
How the slot reader picks the job kind and the candidate footprint for a ticket with an earlier build: a retired (--keep) or abandoned build ends that build's finishing tier. The prepared new build is a new start, with the footprint of its own worktree (empty and complete until it commits). Check whether an unknown candidate with no blockers should be refused at all.

## Leaves alone
Real fix rounds and resumes of a live build (same terminal or report round).

## How to check
- A ticket whose last build was retired with --keep, then prepared again with no commits: ranked new, footprint complete and empty, granted when a slot is free.
- A real fix round on a live build is still ranked fix_round.
- An unknown candidate with no blockers is decided by the policy chosen here, pinned by a test.

## Risk or cost
Medium: slot ranking; run verify-collisions.

## Visual change
No
