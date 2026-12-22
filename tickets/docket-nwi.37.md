---
id: docket-nwi.37
title: "A ticket whose build started and went away never gets a slot again: ready --go says unclaimed, capacity never grants"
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
close_reason: "Merged as #515 (789724f3): a build stopped by its owner rejoins the slot line when released, keeping its history"
stage: "end"
---

## For you
A ticket whose build was started and then went away can get a slot again without anyone knowing the special command: docket puts it back in the slot line, or says plainly what it is waiting for, instead of calling it ready while never granting it.

## How to check
From wait-history fixtures: a ticket's job goes startable, waiting, granted, started, freed, and the ticket is open, approved, unheld, with no build terminal and no report. On the next coordinator read it is back in `docket capacity` waiting (and is granted when a slot is free), and `docket ready --go` shows it as waiting for a slot. Same for kinds new and design_round. A job that is stopped because its build reported (in review, or its design pick pending) still stays out, as today. `excluded.waiting_for_slot` in `docket capacity --json` counts only tickets that are in the line; approved unclaimed tickets that are not in it are counted under their own name. Run `verify-slots` (the slot model check) with the changed lifecycle.

## Visual change
No

## Details
Seen 2026-12-21 on another machine running 87e8c8a9, reported through the Mac checks session. A design-round ticket's own wait-history events were: startable, waiting, granted, left; then startable, waiting, granted, started, freed, and nothing after but seen and collision lines. From then on, with 2 of 10 slots free: `docket capacity` showed granted [], waiting [], next []; `docket ready --go` showed the ticket as `unclaimed`; the dispatch launcher refused it ("not in docket capacity next"). Its coordinator read capacity from the project's main checkout many times, held and released the ticket, and nothing changed.

Cause, in the code at 87e8c8a9: a `freed` line replays to Stopped (`slots/reading.rs:422`; `slots/lifecycle.rs:79,84`). Only a NotStartable job rejoins by itself (`reading.rs:783`). Stopped leaves only by Finished or by an explicit ask (`lifecycle.rs:62`, `NotStartable | Stopped + FinishingAsked => Waiting`), and a hold does not reset it because Left applies only to Waiting or Granted jobs. So a stopped job on a ticket that is startable again has no way back except `docket slot ask <id> resume`, which nothing tells the coordinator to run: `ready --go` says `unclaimed` (build it), and the launcher's `go` asks for a `new` or `design_round` grant that can never come.

Also misleading in the same report: `excluded.waiting_for_slot: 1` while `waiting` was empty. `capacity.rs:527` counts Unclaimed, WaitingForSlot and Granted pickups under that one name.

Two ways to fix, for the build to weigh with the slot model: let a Stopped job whose ticket is startable again and has no live build rejoin by itself as its original kind; or keep the explicit ask but make `ready --go` name the state ("stopped; ask to resume") and have the launcher make that ask. The first removes the trap; prefer it unless the model shows it can over-admit.

Workaround used: `docket slot ask <id> resume` from the project's main checkout.

## Notes
- 2026-12-21 user: [instruction 83ab791b706d stop round 1 terminal t632] Owner (2026-12-21 21:02 UTC, owner-chat): pause all build sessions, "Stop everything". Interrupt this build where it stands; do not continue, send back, relaunch or launch anything new in this repo until the owner says to resume. Desktop load average is 48 and the Omarchy menus have stopped responding.
- 2026-12-21 user: [instruction 83ab791b706d acting] checking t632
- 2026-12-21 user: [instruction 83ab791b706d done] t632 state=live status=idle held
- 2026-12-22 user: [instruction f3330aa910a5] resume docket-nwi.37
- 2026-12-22 user: [instruction f3330aa910a5 acting] owner accepted docket-q-488650b091db8ff1
- 2026-12-22 user: [instruction f3330aa910a5 done] owner accepted docket-q-488650b091db8ff1 on 2026-12-22; stop already completed
- 2026-12-22 user: [instruction 9d1e20de1b77] Owner (2026-12-22, owner-chat): "resume". Lift the hold placed for the 2026-12-21 21:02 "Stop everything" pause and carry on with this build from where it stopped (resume, or relaunch if its session is gone), within the normal build limit and slot order. The owner did not lower the limit. Watch desktop load: the pause was for load 48 and fork failures.
- 2026-12-22 user: [instruction 9d1e20de1b77 acting] resuming per owner: no stop hold remains; continuing within slot order
- 2026-12-22 user: [instruction 9d1e20de1b77 done] resumed in t6gh on its slot grant; continuation sent
