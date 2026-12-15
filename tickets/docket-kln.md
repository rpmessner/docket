---
id: docket-kln
title: "Design approval 2: review and pick a pictured option on the question card"
type: feature
status: closed
priority: 2
parent: null
blocked_by: ["docket-1ob","docket-n63"]
related: ["docket-86l"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-14
closed: 2026-12-14
close_reason: "Design question card with stacked pictured options, slideshow, per-option Pick, failed-picture retry and superseded state; pick approves the exact proposal. Gate 0 on top of the approval cutover."
---

## What
Open the proposal images from the resting and the open question card (same slideshow as docket-1ob), with loading and failure states. Pick, reopen, pick Neither, supersede with a changed proposal; the verdict read from another worktree is right at every step. Visible change: starts with its own design pass.

Blocked by: slice 1 and docket-1ob.

Spec: docs/specs/design-approval.md (docket-86l, pull request https://github.com/rpmessner/docket/pull/167), section Build slices.

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
