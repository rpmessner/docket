---
id: docket-lqi.4
title: "macOS C: address one window from the CLI"
type: task
status: closed
priority: 2
parent: docket-lqi
blocked_by: ["docket-lqi.3"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-16
close_reason: "Owner ran scripts/mac/check-control.sh on work_mac at the integration branch on 2026-12-17 (step docket-s-22865821c9050da7): A ok, B ok, RESULT: PASS."
---

M4. Claim before bind, bounded I/O, stale and ambiguous peers tested. Owner verifies state, send and events in isolated runtimes.

Spec: docs/specs/macos.md. Slice table: builds/docket-lqi.1/report.md (Round 2). Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac; every interactive Mac check is the owner's, asked for as one exact step.

## Notes
- 2026-12-15 user: Merged (pull request 230); hosted Mac run 49626880091 passed. Two real windows on a Mac screen are unchecked.
- 2026-12-16 user: Merged as pull request 255; the ticket stays open until the control check has run on the Mac.
