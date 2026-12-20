---
id: docket-nwi.14
title: "Refuse slot-wait holds"
type: task
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 399."
stage: "end"
---

## For you
Hold creation refuses a reason that speaks of a build slot, the build limit or capacity, pointing to waiting for a slot.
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
Draft ID D6. Spec: docs/specs/build-slots.md; pack: docs/specs/build-slots.design.md.

- Blocked by: none
- Visible: no

**What to build.** Hold creation refuses a reason that speaks of a build slot, the build limit or capacity, pointing to waiting for a slot. Word list left to the builder.

**Acceptance.**
- [ ] "waiting for a build slot (8 of 8 in use)" is refused with "This hold is a slot wait. Docket shows slot waits itself: leave the ticket as waiting for a slot." (baseline: 19 such holds on 2026-12-18).
- [ ] A hold on a real dependency with an unrelated reason still works.

## Notes
- 2026-12-19 docket: Backlog: Deferred by request
