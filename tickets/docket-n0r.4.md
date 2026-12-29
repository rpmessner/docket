---
id: docket-n0r.4
title: "Choose what needs your Go"
type: feature
status: closed
priority: 2
parent: docket-n0r
blocked_by: ["docket-n0r.3"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-25
closed: 2026-12-26
close_reason: "Merged in PR #615: a project that follows settings sets Go on clear builds and waits for the owner on risky ones; the owner's Go and Approve win"
stage: "end"
---

## For you
You choose what needs your Go: every ticket, epics that cover their tickets, or everything except small bugs and chores.

## Why now
Today epics always cover their tickets, and nothing starts alone.

## Touches
- The queue of work ready to start, and why each ticket is or isn't in it

## Leaves alone
- Work you have already approved
- Visual bugs and chores, which always wait

## How to check
On a scratch project set to "bugs and chores start alone", file a chore: it becomes ready without you. File a visual bug: it waits.

## Risk or cost
An agent could label its own work a chore to start it. The type is fixed when the build starts, and review looks for this.

## Visual change
No

## Details
Decisions 6 (starting work), 11.

- [ ] "Every ticket" stops a child from inheriting its epic's Go
- [ ] A ticket that started alone is recorded as started by settings, never as the owner's Go

Spec: docket `docs/specs/project-settings.md`. Design pack: docket `docs/specs/project-settings.design.md`. Both approved in docket-q-b9f60f3566fe6a31; this breakdown in docket-q-8d5e012a7f6c8fcb.

## Notes
- 2026-12-25 docket: Backlog: Deferred by request
