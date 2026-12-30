---
id: docket-8xg.5
title: "Triage on another machine's tab"
type: feature
status: closed
priority: 2
parent: docket-8xg
blocked_by: ["docket-8xg.3"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: 2026-12-29
close_reason: "Merged in #676: read-only Triage on another machine's tab"
---

## For you
Another machine's tab shows its own First, In turn and Paused columns, to read only.

## Why now
Timeline works on another machine's tab today, so Triage needs to before Timeline can go.

## Touches
- The Triage page on another machine's tab
- What machines tell each other

## Leaves alone
- Changing another machine's list or pauses

## How to check
Open the other machine's tab. Its columns match what its own window shows, and there are no buttons to change them.

## Risk or cost
Medium. You pick from pictures before it is built.

## Visual change
Yes

## Details
Decision 23.

- [ ] A machine whose docket is too old says so, and its other tabs work
- [ ] Out of contact: its last page and how old it is

Spec: `docs/specs/triage.md`. Design pack: `docs/specs/triage.design.md`. Both approved in docket-q-31b764eee673995b; this breakdown in docket-q-5d97aacdb7750363. Layout B, three columns, picked in docket-q-db5bb66eb61e8e7a.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
