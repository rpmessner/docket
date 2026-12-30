---
id: docket-8xg.2
title: "Put work first in the start order"
type: feature
status: closed
priority: 2
parent: docket-8xg
blocked_by: ["docket-8xg.1"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: 2026-12-28
close_reason: "Merged in #665: Do first and the First control; First goes ahead of priority tiers for slots"
---

## For you
Do first on a ticket's own page, with an order you set across all projects. Free slots go down your list, including whatever the listed work waits for.

## Why now
Today a ticket's priority is the fifth rule in the start order, and the window can't change it.

## Touches
- The order docket gives out slots
- A ticket's own page: Do first, Not first and its place
- An owner-only command that does the same

## Leaves alone
- Each project's one guaranteed slot, and project limits
- Approval: putting work first doesn't approve it
- Priority numbers on tickets

## How to check
Put a blocked ticket first. The next shared slot goes to something it waits for, ahead of P0 work that isn't on the list. A project with nothing running still gets its slot.

## Risk or cost
High care. It decides what every project builds next. Builds already begun now also go ahead of new P0 work. You pick from pictures before it is built.

## Visual change
Yes

## Details
Decisions 1 to 6 and 24.

**Consumes:** the pause record. **Produces:** the First list, and each ticket's place on it.

- [ ] Spec checks 1, 2 and 6
- [ ] The new order matches the table in the design pack, tested pair by pair
- [ ] Formal check extended with the `verify-slots` skill: the list never takes a project's guaranteed slot, and a paused ticket is never given one
- [ ] Blockers of blockers in other projects count; a circle of blockers doesn't hang the read
- [ ] A closed ticket or epic leaves the list by itself
- [ ] Choosing Do first on paused work ends its pause, and the other way round
- [ ] Replaying recent slot history with an empty list changes only the begun-builds-before-P0 cases

Spec: `docs/specs/triage.md`. Design pack: `docs/specs/triage.design.md`. Both approved in docket-q-31b764eee673995b; this breakdown in docket-q-5d97aacdb7750363. Layout B, three columns, picked in docket-q-db5bb66eb61e8e7a.

Where Do first sits on a ticket's own page follows `docs/specs/controls.md`, decision 15: Do first is the button once a ticket is approved, and Pause is behind "⋯". If docket-euh.5 isn't built yet, put it beside Approval and docket-euh.5 moves it.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
