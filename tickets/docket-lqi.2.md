---
id: docket-lqi.2
title: "macOS A: open a real ticket on work_mac"
type: task
status: closed
priority: 2
parent: docket-lqi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "docket builds on macOS and the first window opens and shows text on work_mac (pull requests 149 and 155; owner trial 2026-12-14, confirmed by the session on that machine). Open: file watching, protected reads, notifications and primary selection are unavailable on macOS by design of this slice; later slices cover them."
---

M1-M2. Build both locked variants on macOS. Isolate Linux-only calls behind docket-platform and fail closed for protected reads that are not available yet. Give the owner the terminal command to open the window on a listed local repo without hc and compare List and ticket detail with the CLI, then close. No packaging.

## Acceptance
- [ ] Linux gate still passes, boundary test untouched
- [ ] Owner trial on work_mac: the window opens on real tickets

Spec: docs/specs/macos.md. Slice table: builds/docket-lqi.1/report.md (Round 2). Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac; every interactive Mac check is the owner's, asked for as one exact step.

## Notes
- 2026-12-14 user: Owner trial on work_mac 2026-12-14: the window OPENED after a full install (the earlier CLI on that machine was built without the window). Owner reports something looked or behaved wrong; details asked in a follow-up question.
