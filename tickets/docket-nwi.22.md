---
id: docket-nwi.22
title: "Live week check and README"
type: task
status: closed
priority: 2
parent: docket-nwi
blocked_by: ["docket-nwi.11","docket-nwi.12","docket-nwi.13","docket-nwi.16","docket-nwi.17","docket-nwi.18","docket-nwi.19"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-27
close_reason: "Merged in #636"
stage: "end"
---

## For you
Live week check and README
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
Draft ID D14. Spec: docs/specs/build-slots.md; pack: docs/specs/build-slots.design.md.

- Blocked by: D3, D4, D5, D8, D9, D10, D11, S1, S2
- Visible: no

**Acceptance.**
- [ ] After one week of use, D13 gives each project's slot-wait p90 (target under 10 minutes) and Go → start p90 against baselines docket 13.2 h, skills 2.9 h, dotfiles 1.4 h.
- [ ] The owner sets the project order in the window and sees the Go queue reorder.
- [ ] README updated for build slots at epic close.

## Notes
- 2026-12-19 docket: Backlog: Deferred by request
- 2026-12-19 user: 2026-12-19 coordinator: the skills side of the live check depends on skills sk-sj4 (launcher requires a live grant; waits on docket-nwi.11 and .13) and sk-yrv (go-queue starts docket's grants; waits on sk-sj4).
