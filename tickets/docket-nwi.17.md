---
id: docket-nwi.17
title: "Go queue rows show slot state"
type: task
status: closed
priority: 2
parent: docket-nwi
blocked_by: ["docket-nwi.11","docket-nwi.12","docket-nwi.13"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 436."
stage: "end"
---

## For you
Approved-work rows show slot state and place in line from the history and grants.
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
Draft ID D9. Spec: docs/specs/build-slots.md; pack: docs/specs/build-slots.design.md.

- Blocked by: D3, D4, D5
- Visible: yes. Design round with pictures before the build.

**What to build.** Approved-work rows show slot state and place in line from the history and grants.

**Acceptance (every state with its copy).**
- [ ] Waiting, new start: "waiting for a slot" · "3rd in line · behind docket-x (fix round) and sk-1 (skills' guaranteed slot)".
- [ ] Waiting, design round: "waiting for a slot" · "Design round · 2nd in line" (no longer "Needs design approval").
- [ ] Waiting, finishing: "waiting for a slot" · "Fix round · next in line".
- [ ] Granted: "slot granted" · "Start by 14:32".
- [ ] Lapsed: "waiting for a slot" · "Slot passed on: the coordinator didn't start it by 14:32".
- [ ] Running without a grant: "building" with warning "Started without a slot grant".
- [ ] Loading: "Approved work waits for Herdr" (unchanged). Error: "Slots paused: history not saved (reason). Try again." Empty: "Nothing is waiting for your approval." (unchanged). Parked: "Project parked" (unchanged).
- [ ] Rendered tests for each row state; the picked design matches.

**Pack slice.** UI → "Go queue rows" table.

## Notes
- 2026-12-19 docket: Backlog: Deferred by request
- 2026-12-19 user: Coordinator, 2026-12-19: the window's ready notices have the same cause as the rows. Shell::slot_waits (go/pickup.rs) ranks with limits.capacity, which ignores other projects' unstarted grants, so a ticket waiting in docket capacity (docket-6wr, place 3 behind sk-xr6.14 and sk-zss.3) reads Unclaimed and the wake (wake.rs) pastes '[docket] ready: docket-6wr' to the coordinator again and again. Acceptance addition: the window's ready wake reads the same slot queue as docket capacity: it sends nothing for a waiting ticket, and a grant sends only the grant notice.
