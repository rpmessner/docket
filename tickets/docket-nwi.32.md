---
id: docket-nwi.32
title: "A released --self slot stays taken after its terminal closes"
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
close_reason: "Merged in #513: a released self slot is free once its terminal closes"
stage: "end"
---

## For you
A `--self` build can keep a slot after its terminal closes. If `docket slot release` runs while the ticket's terminal is still working, the next read logs the turn as an ungranted start, and after the terminal closes the slot record still holds one slot (running 1, free 0) until the ticket closes or is released again. Other work waits for a slot nobody is using.

## How to check
Replay from the docket-nwi.15 formal check against the real binary: `docket slot self <id>`, then `docket slot release <id>` while the ticket's terminal is working, then close the terminal; `docket capacity` should show the slot free again. The verify-slots skill's known-gap assertion for this case must flip (it fails with "update the known gaps" when fixed); update it.

## Visual change
No

## Details
Found by the build-slot formal check (docket-nwi.15, `.agents/skills/verify-slots/`, `crates/docket-core/src/slots/reading/capacity_model.rs`). Job kind `self`. The capacity property itself (never over the total) holds; this is a slot that is never given back.

## Notes
- 2026-12-21 user: [instruction c07eb64c27b7 stop round 1 terminal t65n] Owner (2026-12-21 21:02 UTC, owner-chat): pause all build sessions, "Stop everything". Interrupt this build where it stands; do not continue, send back, relaunch or launch anything new in this repo until the owner says to resume. Desktop load average is 48 and the Omarchy menus have stopped responding.
- 2026-12-21 user: [instruction c07eb64c27b7 acting] checking t65n
- 2026-12-21 user: [instruction c07eb64c27b7 paused] t65n state=live status=None held: stop not confirmed
- 2026-12-22 user: [instruction c07eb64c27b7 done] lookup 2026-12-22: build , not running a gate; held since the stop
- 2026-12-22 user: [instruction 3c26c5e7646d] resume docket-nwi.32
- 2026-12-22 user: [instruction 3c26c5e7646d acting] owner accepted resume question docket-q-488650b091db8ff1
- 2026-12-22 user: [instruction 3c26c5e7646d done] owner accepted docket-q-488650b091db8ff1 on 2026-12-22; stop completed; builds resume one at a time on slot grants
- 2026-12-22 user: [instruction 5f8e9ec692d7] Owner (2026-12-22, owner-chat): "resume". Lift the hold placed for the 2026-12-21 21:02 "Stop everything" pause and carry on with this build from where it stopped (resume, or relaunch if its session is gone), within the normal build limit and slot order. The owner did not lower the limit. Watch desktop load: the pause was for load 48 and fork failures.
- 2026-12-22 user: [instruction 5f8e9ec692d7 acting] resuming per owner: no stop hold remains; continuing within slot order
- 2026-12-22 user: [instruction 5f8e9ec692d7 done] merged in #513 (7db0b7b1) on owner Approve; ticket closed
