---
id: docket-nwi.18
title: "Builds menu shows total, guaranteed and shared"
type: task
status: closed
priority: 2
parent: docket-nwi
blocked_by: ["docket-nwi.10","docket-nwi.11"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 435."
stage: "end"
---

## For you
Builds menu shows total, guaranteed and shared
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
Draft ID D10. Spec: docs/specs/build-slots.md; pack: docs/specs/build-slots.design.md.

- Blocked by: D2, D3
- Visible: yes. Design round with pictures before the build.

**Acceptance (every state with its copy).**
- [ ] Indicator: "6 running · 1 granted · 3 waiting"; full: "8 running · 3 waiting: all slots busy"; lent: adds "· 2 lent".
- [ ] Title "Builds: 8"; unset stays "Set build limit".
- [ ] Panel: "Total: 8" with −, + and Clear; "Guaranteed: 3 (docket, skills, dotfiles)" and "Shared: 5" read-only; repo cap row and "0 pauses builds" unchanged.
- [ ] More unparked projects than the total: "Shared: 0 · 4 projects share 3 slots" in the muted color.
- [ ] Loading "Running: unknown · Approved work waits for Herdr"; error "Build limit not saved: reason. Try again." (both unchanged).
- [ ] A far machine shows its own numbers.

**Pack slice.** UI → "Builds menu"; the menu machine is unchanged (Closed/Open, Change saves).

## Notes
- 2026-12-19 docket: Backlog: Deferred by request
