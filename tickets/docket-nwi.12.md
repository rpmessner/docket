---
id: docket-nwi.12
title: "Unused grants lapse and pause their project"
type: task
status: closed
priority: 2
parent: docket-nwi
blocked_by: ["docket-nwi.11"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 413."
stage: "end"
---

## For you
A grant not started within 10 minutes lapses on the next read: log lapsed, the slot is ranked again, the job returns to waiting, and the project is paused for grants until its coordinator next reads its grants (log seen).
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
Draft ID D4. Spec: docs/specs/build-slots.md; pack: docs/specs/build-slots.design.md.

- Blocked by: D3
- Visible: no (the window row is D9)

**What to build.** A grant not started within 10 minutes lapses on the next read: log lapsed, the slot is ranked again, the job returns to waiting, and the project is paused for grants until its coordinator next reads its grants (log seen). A capacity read from that project's checkout counts as the read.

**Acceptance.**
- [ ] Granted at 14:22, no start: a read at 14:32 logs lapsed and grants the slot to the next job.
- [ ] The paused project gets no grant until its coordinator's capacity read logs seen; then its job is granted at the next free slot.
- [ ] A read from the window does not lift the pause.

**Pack slice.** Flow "An unused grant lapses" (pack, Flows).

## Notes
- 2026-12-19 docket: Backlog: Deferred by request
