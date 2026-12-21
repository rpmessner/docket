---
id: docket-nwi.19
title: "Project order control in the project menu"
type: task
status: closed
priority: 2
parent: docket-nwi
blocked_by: ["docket-nwi.10"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 437."
stage: "end"
---

## For you
Project order control in the project menu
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
Yes
## Details
Draft ID D11. Spec: docs/specs/build-slots.md; pack: docs/specs/build-slots.design.md.

- Blocked by: D2
- Visible: yes. Design round with pictures before the build.

**Acceptance (every state with its copy).**
- [ ] Unparked rows show their place ("1", "2", "3") and Move up / Move down beside Park and Pin; first row's Move up and last row's Move down disabled.
- [ ] A move saves at once; the Go queue reorders on the next read.
- [ ] One unparked project: no move buttons. Unlisted projects show after the ordered ones, unnumbered.
- [ ] Error: "Project order not saved: reason. Try again." under the row.
- [ ] Parked group unchanged.

**Pack slice.** UI → "Project order".

## Notes
- 2026-12-19 docket: Backlog: Deferred by request
