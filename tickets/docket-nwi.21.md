---
id: docket-nwi.21
title: "Slot-wait report from the history"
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
close_reason: "Merged as pull request 418."
stage: "end"
---

## For you
A read-only report from the wait history: per project and job kind, slot-wait median and p90, Go → start median and p90, idle minutes with work waiting.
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
Draft ID D13. Spec: docs/specs/build-slots.md; pack: docs/specs/build-slots.design.md.

- Blocked by: D3
- Visible: no

**What to build.** A read-only report from the wait history: per project and job kind, slot-wait median and p90, Go → start median and p90, idle minutes with work waiting.

**Acceptance.**
- [ ] On a fixture history the numbers match a hand count.
- [ ] Reads only the history (works after Go marks are deleted at close).

## Notes
- 2026-12-19 docket: Backlog: Deferred by request
- 2026-12-19 user: Coordinator: A. Add an additive total to granted lines (serde default, so old lines count as unmeasured), and say in the report how many minutes were unmeasured. Carry the last known total forward between grants. Name the history format addition in your report's Merge Danger.
