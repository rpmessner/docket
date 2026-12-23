---
id: docket-nwi.33
title: "A build can start on a grant that lapsed after its coordinator read it"
type: bug
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-22
close_reason: "Merged as #518: a build can no longer start on a slot grant that lapsed after its coordinator read it"
stage: "end"
---

## For you
A coordinator can start a build on a grant that has already lapsed, putting the machine one build over your limit. It reads its grant, the grant lapses (10 minutes pass, or the ticket is held), another read gives that slot to other work, and the coordinator then opens its terminal. Docket notices afterwards and marks the turn "Started without a slot grant", but nothing stops it.

## How to check
The verify-slots formal check's known-gap assertion for this interleaving flips (it fails with "update the known gaps" when fixed); update it. A launch on a lapsed grant is refused under the machine lock, in projects with and without collision enforcement.

## Visual change
No

## Details
Found by the build-slot formal check (docket-nwi.15). Projects without collision enforcement have no step that turns a grant into a start under the lock; the collision-enforced redeem path is the mechanism that would close it. The formal check names that redeem path as the next thing to model.

## Notes
- 2026-12-21 user: [instruction 07578558dc35 stop round 1 terminal t65q] Owner (2026-12-21 21:02 UTC, owner-chat): pause all build sessions, "Stop everything". Interrupt this build where it stands; do not continue, send back, relaunch or launch anything new in this repo until the owner says to resume. Desktop load average is 48 and the Omarchy menus have stopped responding.
- 2026-12-21 user: [instruction 07578558dc35 acting] checking t65q
- 2026-12-21 user: [instruction 07578558dc35 paused] t65q state=live status=None held: stop not confirmed
- 2026-12-22 user: [instruction 07578558dc35 done] lookup 2026-12-22: build , not running a gate; held since the stop
- 2026-12-22 user: [instruction 5014f0fa4263] resume docket-nwi.33
- 2026-12-22 user: [instruction 5014f0fa4263 acting] owner accepted resume question docket-q-488650b091db8ff1
- 2026-12-22 user: [instruction 5014f0fa4263 done] owner accepted docket-q-488650b091db8ff1 on 2026-12-22; stop completed; builds resume one at a time on slot grants
- 2026-12-22 user: [instruction 86b1094b3117] Owner (2026-12-22, owner-chat): "resume". Lift the hold placed for the 2026-12-21 21:02 "Stop everything" pause and carry on with this build from where it stopped (resume, or relaunch if its session is gone), within the normal build limit and slot order. The owner did not lower the limit. Watch desktop load: the pause was for load 48 and fork failures.
- 2026-12-22 user: [instruction 86b1094b3117 acting] resuming per owner: no stop hold remains; continuing within slot order
- 2026-12-22 user: [instruction 86b1094b3117 done] resumed in t6gk on its slot grant; continuation sent
