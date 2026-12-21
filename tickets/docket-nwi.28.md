---
id: docket-nwi.28
title: "An owner-urgent ticket waits behind the whole slot queue"
type: bug
status: closed
priority: 1
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 476."
stage: "end"
---

## For you
When you mark something urgent, its build starts at the next free slot, not after everything already waiting.

## Why now
2026-12-20: you asked for the Needs you tab to be undone 'NOW'. docket-1ph.7 was raised to P0, but its capture build queued 18th, behind new work and other projects' rounds, and nothing could move it up. It was also queued as a design round because the ticket carries the design label, though its look was already specified.

## Touches
How the slot queue ranks waiting jobs: P0 ranks first, ahead of other P0-less jobs from any project. Also the job type a design-labelled ticket gets when its Design is 'Specified: the owner described the look'.

## Leaves alone
The slot count, holds, and the order among non-P0 jobs.

## How to check
With a full queue, a P0 ticket's new job is granted the next freed slot. A design-labelled ticket whose look is specified queues as new work, not a design round. Fixture tests over the slot machine.

## Risk or cost
Small; one ranking rule. A P0 flood could starve other work, so P0 stays an owner-only mark.

## Visual change
No
