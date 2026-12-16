---
id: docket-lqi.6
title: "macOS E: reload local changes while idle"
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
close_reason: "Merged; the full hosted Mac test run passed (run 49595075309). Closed on the owner's answer to docket-q-e5a7d466fa8fa81c so dependent Mac work can start. The on-screen check on the owner's Mac is carried by one combined step on docket-lqi; reopen if it fails."
---

M6. Replace the temporary watch failure. Exercise rename, missing roots, in-flight edits and overflow. Measure one-second refresh and idle cost.

Spec: docs/specs/macos.md. Slice table: builds/docket-lqi.1/report.md (Round 2). Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac; every interactive Mac check is the owner's, asked for as one exact step.

## Notes
- 2026-12-15 user: Already merged in pull request 165; the on-screen Mac check is still yours.
