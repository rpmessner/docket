---
id: docket-lqi.14
title: "macOS M: swipe through history"
type: task
status: in_progress
priority: 2
parent: docket-lqi
blocked_by: ["docket-lqi.13"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: null
close_reason: null
---

M11. Trace system gesture delivery first. Check one travel, cancellation, the disabled setting, Graph conflicts and no action replay.

Spec: docs/specs/macos.md. Slice table: builds/docket-lqi.1/report.md (Round 2). Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac; every interactive Mac check is the owner's, asked for as one exact step.

## Notes
- 2026-12-15 user: Part 1 merged (pull request 228): trace and tests. The swipe translation waits for the owner's trackpad trace.
- 2026-12-16 user: Second swipe trace merged as pull request 271 at 8cc5b27; the translation waits for the owner's detailed trace.
