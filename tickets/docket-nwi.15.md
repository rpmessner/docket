---
id: docket-nwi.15
title: "Formal check: never over the total under concurrent readers"
type: task
status: open
priority: 2
parent: docket-nwi
blocked_by: ["docket-nwi.11","docket-nwi.12"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: null
close_reason: null
---

## For you
Formal check: never over the total under concurrent readers
## Why now
Part of the approved build-slot spec (docs/specs/build-slots.md, owner approval docket-q-ed41066d8bd1d891); breakdown approved in docket-q-d61778452a6aff67.
## Touches
See Details.
## Leaves alone
Anything outside this ticket's Details; other slices of docket-nwi.
## How to check
The Acceptance checks under Details.
## Risk or cost
Part of slot allocation for every project on this machine; see the spec's Merge-risk notes.
## Visual change
No
## Details
Draft ID D7. Spec: docs/specs/build-slots.md; pack: docs/specs/build-slots.design.md.

- Blocked by: D3, D4
- Visible: no
- The owner starts `create-formal-verification-skill` on the built code (pack: "Formal check: recommended").

**Acceptance.**
- [ ] A repo-local verify skill checks that granted plus running never exceeds the total with two readers taking the machine lock, excluding ungranted turns.

## Notes
- 2026-12-19 docket: Backlog: Deferred by request
