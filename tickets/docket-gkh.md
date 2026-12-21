---
id: docket-gkh
title: "Design approval 4: launcher and closeout contract with skills (sk-77y)"
type: task
status: closed
priority: 2
parent: null
blocked_by: ["docket-kln"]
related: ["docket-86l"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Pinned the question show JSON the skills launcher reads with typed tests, documented the field list, added a scratch checker that runs the real skills checks, and fixed holds on design questions. Gate 0."
---

## What
Exercise the launcher contract against fixtures and the real CLI: question show --json returns design_approved, proposal, approved_option; wrong-ticket launches and incomplete marked pull bodies are refused; the unmarked path is preserved.

Blocked by: slice 2 and skills sk-77y.

Spec: docs/specs/design-approval.md (docket-86l, pull request https://github.com/rpmessner/docket/pull/167), section Build slices.

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
- 2026-12-14 user: Skills side, 2026-12-14: sk-77y (skills pull request 80) gates launches now on a generic question with image evidence and a brief line 'Approved: <question id>'. Its switch to this contract is a follow-up in skills, built once docket-n63 and docket-kln are installed: tell the skills coordinator then, and it joins this contract test.
