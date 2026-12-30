---
id: docket-boo.6
title: "Epics, other work and Landed on Home"
type: feature
status: closed
priority: 2
parent: docket-boo
blocked_by: ["docket-boo.5"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: 2026-12-28
close_reason: "Merged in #672: Home shows epics and other work, and Landed, below the lanes"
---

## For you
Below the lanes, Home shows one line per epic with its progress and what's holding it, every standalone ticket by name, and what landed today and yesterday.

## Why now
Today you see counts per epic and at most three standalone tickets by name.

## Touches
- The new Home page

## Leaves alone
- How Graph shows epics
- What closing an epic or moving it to Backlog does

## How to check
Open Home for all projects. Each epic says what it mostly waits for, and every ticket outside an epic is listed under its project.

## Risk or cost
Small to medium. You pick from pictures before it is built, starting from layout B.

## Visual change
Yes

## Details
Decisions 22 to 26 and 29.

- [ ] Moving epics first, then held, then finished ones not closed, then not started; grouped by project in All projects, in the owner's project order
- [ ] The count matches Graph; an epic inside an epic is indented under it; an epic with no tickets says so
- [ ] Move to Backlog and Close epic keep today's confirmation
- [ ] Landed: Today and Yesterday with a count, the latest five and the rest one click away; no times
- [ ] Merging and closing a ticket moves it to Landed (check 5)
- [ ] Empty: "No open work." and "Nothing landed today or yesterday."

Spec: docket `docs/specs/home.md`. Design pack: docket `docs/specs/home.design.md`. Both approved in docket-q-db6e47c0565b684f; this breakdown in docket-q-0ef0f70a6ef8a409. Mockup: layout B, picked in docket-q-60d972c9905a2085.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
