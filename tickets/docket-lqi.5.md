---
id: docket-lqi.5
title: "macOS D: launch Docket.app from the Dock"
type: task
status: in_progress
priority: 2
parent: docket-lqi
blocked_by: ["docket-lqi.4"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: null
close_reason: null
---

M5. Install the local bundle and the matching CLI. Verify concurrent starts, focus, minimized reopen, session retention and reinstall.

Spec: docs/specs/macos.md. Slice table: builds/docket-lqi.1/report.md (Round 2). Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac; every interactive Mac check is the owner's, asked for as one exact step.

## Notes
- 2026-12-16 user: Merged as pull request 269 at 56c085a; the installed app's behaviour on the Mac is the owner's check.
