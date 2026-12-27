---
id: docket-boo.3
title: "What each blocked ticket really waits for"
type: feature
status: in_progress
priority: 2
parent: docket-boo
blocked_by: ["docket-boo.1"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: null
close_reason: null
stage: "merge-approval"
---

## For you
Blocked tickets are grouped by the thing at the end of the chain, with how many each one holds up. Things waiting for you come first.

## Why now
58 of 108 open tickets waited on another ticket on 26 December. One row each would bury the few that matter.

## Touches
- The shared ticket state and its command

## Leaves alone
- Holds and blockers themselves: nothing is cleared or changed
- What any view shows today

## How to check
Run the command for all projects. The groups add up to the number of blocked tickets, and the first ones name something you can do.

## Risk or cost
Small to medium. Chains cross projects and can go in circles.

## Visual change
No

## Details
Decisions 16 to 20.

**Produces:** a list of causes, each with its kind, its own state, its project and the tickets it holds up.

- [ ] Every blocked ticket counts once, and Blocked equals the sum of its groups (check 2)
- [ ] Several blockers: the owner first, then the cause holding up most, then the lowest number
- [ ] A cause in another project, in Backlog or not approved is named as such
- [ ] A circle of tickets is one group, "Waiting for each other"
- [ ] A passed date says "Was due" and stays blocked
- [ ] Planning that needs the owner is one group per map

Spec: docket `docs/specs/home.md`. Design pack: docket `docs/specs/home.design.md`. Both approved in docket-q-db6e47c0565b684f; this breakdown in docket-q-0ef0f70a6ef8a409. Mockup: layout B, picked in docket-q-60d972c9905a2085.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
