---
id: docket-dnc.12
title: "Merge approval rule in the hook"
type: task
status: open
priority: 2
parent: docket-dnc
blocked_by: ["docket-dnc.11"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: null
close_reason: null
---

## What to build
Decision 21: the global hook blocks `gh pr merge` unless `docket question show` reports an accepted confirm question naming that pull request, with house-guard test cases.

Ask first: Ryan confirms before this goes live.

## Acceptance
- [ ] A merge with no question, an open question, a declined one, or one naming another pull request is blocked; an accepted one is allowed
- [ ] Ryan confirmed go-live

Spec: docs/specs/docket.md (approved 2026-12-12). Design pack: docs/specs/docket.design.md.
