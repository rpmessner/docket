---
id: docket-nwi.3
title: "What counts as finishing work, and how it uses slots"
type: decision
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:grilling"]
created: 2026-12-18
closed: 2026-12-18
close_reason: "Finishing work goes first in the queue and takes a normal slot; no preemption; design rounds take slots like new starts."
---

## For you
Decide what counts as finishing work and how it uses slots.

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
Which kinds of work count as 'finishing work already in flight' and rank first: fix rounds after a send-back, resumes after a quota or harness stall, a build stepping up a model, a design round for an approved ticket, the real build after a design pick? Does finishing work take a slot like any build, take a reserved slot, or briefly go over the limit? What if a slot frees while finishing work and a new start are both waiting?

## Notes
- 2026-12-18 user: Owner answer (docket-q-33a7778385343375): yes to all four. 1) Finishing work means a ticket whose build already exists: a fix round after a send-back, a resume after a quota, harness or auth stall, a model step-up after stuck rounds, and the real build after a design pick. A first design round is a new start. 2) Finishing work takes a normal slot but goes first in the queue; no reserved slots, never over the limit. 3) No preemption: a running build is never stopped to make room. 4) Design rounds take a slot and rank like a new start of their ticket; their wait shows as waiting for a slot, not needs_design.
