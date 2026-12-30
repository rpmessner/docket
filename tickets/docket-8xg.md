---
id: docket-8xg
title: "Triage: choose what goes first, and pause the rest"
type: epic
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-boo","docket-g4i"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: 2026-12-29
close_reason: "All tickets closed"
---

## For you
A Triage page replaces Timeline. You put epics and tickets first, pause others without losing your approval, and see what holds up the ones you want first.

## Why now
You asked to see "what's blocking the things I want done first from moving forward" and to drive it from one place. Today the window can't put work first, and docket refuses to pause blocked work.

## Touches
- The order builds start in
- Pausing, on tickets and whole epics
- Timeline, which goes away

## Leaves alone
- Home and Graph
- A ticket's priority, blockers and text
- Builds that are already running

## How to check
Put something first, pause something else, and run a working day on it without asking an agent to do either.

## Risk or cost
Medium to large. It changes the order builds start in, so that part gets a formal check.

## Visual change
Yes

## Details
Goal, non-goals, decisions, rules and checks are in the spec. Order: pause, then First, then the page, then Timeline goes.

Spec: `docs/specs/triage.md`. Design pack: `docs/specs/triage.design.md`. Both approved in docket-q-31b764eee673995b; this breakdown in docket-q-5d97aacdb7750363. Layout B, three columns, picked in docket-q-db5bb66eb61e8e7a.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
