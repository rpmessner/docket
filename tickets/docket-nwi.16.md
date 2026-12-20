---
id: docket-nwi.16
title: "Grant notices to the coordinator"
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
close_reason: "Merged as pull request 414."
stage: "end"
---

## For you
Each new grant sends one notice on the existing coordinator notice route, deduplicated like ready notices: "Slot granted: docket-abc, fix round.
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
Draft ID D8. Spec: docs/specs/build-slots.md; pack: docs/specs/build-slots.design.md.

- Blocked by: D3
- Visible: no

**What to build.** Each new grant sends one notice on the existing coordinator notice route, deduplicated like ready notices: "Slot granted: docket-abc, fix round. Start it by 14:32." Parked or unreachable routes behave as ready notices do today.

**Acceptance.**
- [ ] One grant gives one notice, even when the window and a CLI read both see it.
- [ ] A lapsed then re-granted job gives a second notice with the new time.

## Notes
- 2026-12-19 docket: Backlog: Deferred by request
