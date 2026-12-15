---
id: docket-ckt
title: "Work approval 1: check the six answers in core"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-wzf"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Shared six-answer check in core (work_approval::check) with the spec refusal table as tests; docket-av0 fails, the spec examples pass; no callers yet. Gate 0."
---

## For you
The command and the card will agree on which answers are missing. This slice adds the shared check only.
## Why now
The badge ticket passed review without naming the warnings that would lose colour.
## Touches
The core ticket validator, Markdown sections and design label checks in the Work approval spec.
## Leaves alone
Ticket storage, Go writes, command output and the window.
## How to check
Replay docket-av0 and a short complete chore. Only the chore passes. Table-test each refusal,
both scope lines missing together, examples inside code and Notes, and conflicting labels.
## Risk or cost
A quoted heading could pass as a real answer. Test against rendered Markdown structure.
## Visual change
No

Spec: docs/specs/work-approval.md (pull request https://github.com/rpmessner/docket/pull/173).

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
