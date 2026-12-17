---
id: docket-lqi.8
title: "macOS G: follow the journal across rotation"
type: task
status: closed
priority: 2
parent: docket-lqi
blocked_by: ["docket-lqi.4"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-16
close_reason: "Merged as pull request 268 at 8f5b4ea. Tests only; no writer defect found. The three new journal tests passed on GitHub's macOS runner (run 49947670288) and here."
---

M8. Verify permissions, concurrent writers, rotation and failure isolation through ui events.

Spec: docs/specs/macos.md. Slice table: builds/docket-lqi.1/report.md (Round 2). Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac; every interactive Mac check is the owner's, asked for as one exact step.
