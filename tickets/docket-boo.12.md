---
id: docket-boo.12
title: "A hold can wait for a machine"
type: feature
status: closed
priority: 2
parent: docket-boo
blocked_by: ["docket-boo.9"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-29
close_reason: "Merged in #681: a hold can wait for a named machine"
---

## For you
Work that waits for a machine, such as a Mac, says so and is grouped with other waits like it.

## Why now
Today such a hold is free text or filed as a date, so docket cannot group it.

## Touches
- What a hold can wait for
- The list of causes

## Leaves alone
- Existing holds, which keep their text under "Other reasons"
- Clearing holds: a coordinator still does that

## How to check
Hold a scratch ticket until a machine is available. Home lists it under dates and machines, with the machine's name.

## Risk or cost
Small.

## Visual change
No

## Details
Decisions 16 and 21. It adds a row in a group Home already shows, so nothing new is drawn.

- [ ] A hold names a machine docket knows, and refuses one it does not
- [ ] An older docket reading such a hold still shows the ticket as held
- [ ] A public project never gets a private machine or project name from this

Spec: docket `docs/specs/home.md`. Design pack: docket `docs/specs/home.design.md`. Both approved in docket-q-db6e47c0565b684f; this breakdown in docket-q-0ef0f70a6ef8a409. Mockup: layout B, picked in docket-q-60d972c9905a2085.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
