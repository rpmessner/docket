---
id: docket-1cb
title: "Design approval 5: a marked pull request without captures cannot be approved"
type: feature
status: closed
priority: 2
parent: null
blocked_by: ["docket-1ob","docket-kln"]
related: ["docket-86l"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-14
closed: 2026-12-14
close_reason: "Marked pull requests are checked on the card against the picked design (lines and Before/After per change); gaps listed, Approve unavailable until fixed, Send back carries the list, recheck at the click. Owner pick on the design card. Gate 0."
---

## What
On the pull request card: check Tickets, Design and Visual change lines and the before/after pairs for each change of the picked option; list what is missing; Approve unavailable until fixed. Replay the pull request 158 badge case. Merge receipt and Send back paths stay separate. Visible change: starts with its own design pass.

Blocked by: slice 2, docket-1ob, docket-uj3.

Spec: docs/specs/design-approval.md (docket-86l, pull request https://github.com/rpmessner/docket/pull/167), section Build slices.

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
