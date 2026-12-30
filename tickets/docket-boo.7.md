---
id: docket-boo.7
title: "One epic on Home"
type: feature
status: closed
priority: 2
parent: docket-boo
blocked_by: ["docket-boo.6"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: 2026-12-28
close_reason: "Merged in #675: click an epic on Home to see only its tickets"
---

## For you
Click an epic to see the same lanes with only its tickets, then go back to where you were.

## Why now
The Board's epic view goes away with the Board, and this takes its place.

## Touches
- The new Home page
- The epic that Home and Graph share

## Leaves alone
- Graph
- Coordinators for large epics, which start from here as today

## How to check
Click an epic halfway down Home, look at its lanes, press Escape. You are back at the same place.

## Risk or cost
Small to medium. You pick from pictures before it is built, starting from layout B.

## Visual change
Yes

## Details
Decision 27.

- [ ] Tickets of an epic inside it are included, and causes outside it are still named
- [ ] Home and Escape return to the same scroll position
- [ ] Switching to Graph stays on the same epic, and back
- [ ] "Start coordinator" works for that epic
- [ ] Pictures of a busy epic, an epic with nothing moving and an epic with no tickets

Spec: docket `docs/specs/home.md`. Design pack: docket `docs/specs/home.design.md`. Both approved in docket-q-db6e47c0565b684f; this breakdown in docket-q-0ef0f70a6ef8a409. Mockup: layout B, picked in docket-q-60d972c9905a2085.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
