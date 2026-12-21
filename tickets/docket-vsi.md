---
id: docket-vsi
title: "macOS: docket-platform builds with a warning"
type: bug
status: closed
priority: 4
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: 2026-12-16
close_reason: "Merged as pull request 287 at ffde8ddb: the macOS warning is gone and the Mac CI job denies warnings (owner-approved lint change docket-q-cc3effa9b2e14b82); GitHub's full macOS run passed on the branch."
---

## For you

Clear the one compile warning `docket-platform` gives when built on macOS (seen 2026-12-17 when the control check built the window there; it says cargo fix can apply the suggestion). The gate on this machine denies warnings but never compiles the macOS code, so it slipped through.

## How to check

A macOS build of the workspace prints no warnings, and the gate or CI builds the macOS code with warnings denied so it cannot come back.

## Visual change

No

## Notes
- 2026-12-16 docket: Backlog: Deferred by request
