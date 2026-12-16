---
id: docket-lqi.20
title: "macOS S: check the Mac build on pull requests"
type: task
status: closed
priority: 2
parent: docket-lqi
blocked_by: ["docket-lqi.2"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-15
close_reason: "The Mac check passed on the integration branch (manual run 49470786624, 2026-12-15) after the fixes; the workflow is enabled again and runs for pull requests into main or by hand. Owner chose Warn only; that behaviour is docket-5h3 (pull request 203)."
---

M16. Hosted macOS job builds both variants, compiles workspace tests and runs display-free suites. List exclusions and show that failures block the job (owner answer docket-q-3cd0dc60a1ba1875).

Spec: docs/specs/macos.md. Slice table: builds/docket-lqi.1/report.md (Round 2). Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac; every interactive Mac check is the owner's, asked for as one exact step.
