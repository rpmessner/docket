---
id: docket-zoy
title: "Specs: bring docs/specs up to date with the window (Backlog order, approval groups, Stuck, pull request order)"
type: chore
status: in_progress
priority: 3
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: null
close_reason: null
---

## For you

The spec documents describe the window as it is, so agents that read them stop building against the old layout.

## Why now

Found on 2026-12-16 by the README build (docket-yqz): `docs/specs/docket.md` (around lines 653, 727, 751-758, 852, 1001) still describes the old Backlog order, the old approval groups and a Stalled section, and pull requests oldest first; `docs/specs/work-approval.md:62` uses Awaiting approval; `docs/specs/pull-approval.md:89-91` describes a confirm question for tracked repos and the long Send back label.

## Touches

The three files under `docs/specs/`.

## Leaves alone

The README (done in docket-yqz) and all code.

## How to check

Each corrected statement is listed in the report with the code that supports it, as the README build did.

## Risk or cost

Small.

## Visual change

No

## Notes
- 2026-12-16 docket: Backlog: Deferred by request
