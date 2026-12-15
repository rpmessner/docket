---
id: docket-2jf
title: "Design approval 3: a marked ticket without a pick is not dispatched"
type: feature
status: closed
priority: 2
parent: null
blocked_by: ["docket-kln"]
related: ["docket-86l"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-14
closed: 2026-12-14
close_reason: "Design tickets without a current pictured pick are not dispatched: needs_design pickup with reasons, excluded from next and wakes, counted in capacity, and a tinted callout on Work approvals (owner pick on the design card). Gate 0."
---

## What
Every row of the dispatch table in core and the CLI: docket ready and ready --go --json report needs_design with its reason; excluded from capacity.next and ready wakes; shown on Work approvals as Needs design approval.

Blocked by: slice 2.

Spec: docs/specs/design-approval.md (docket-86l, pull request https://github.com/rpmessner/docket/pull/167), section Build slices.

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
