---
id: docket-lqi.11
title: "macOS J: route live builds and wakes with optional Herdr"
type: task
status: closed
priority: 2
parent: docket-lqi
blocked_by: ["docket-lqi.5","docket-lqi.6"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-17
close_reason: "Merged as pull request 296 at e3b64a87 after the owner's Approve; Mac runs passed; installed on the desktop at 1f3b796e. work_mac install follows the Mac routine with the owner's OK."
---

M9. Check hc and the app separately. Verify labels, one wake, routing and focus. Simulate absence and check Local, unknown capacity and saved answers.

Spec: docs/specs/macos.md. Slice table: builds/docket-lqi.1/report.md (Round 2). Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac; every interactive Mac check is the owner's, asked for as one exact step.

## Notes
- 2026-12-16 user: 2026-12-17: Mac check docket-lqi.11-mac-1 requested at 449022665b9fbe91623c7cd9f2001877d21311e2 (branch feat/docket-lqi.11-mac-routing): five display-free test commands from report.md; expect 1, 1, 2, 5, 20 passed.
- 2026-12-16 user: 2026-12-17: Mac check docket-lqi.11-mac-1 at 44902266 reported: commands 1-4 pass (1, 1, 2, 5 passed); 5 fail: 19 passed, 1 failed, input_tests::wake::scoped::step_after_move ('Herdr is unavailable' on the isolated step delivery). Sent back.
- 2026-12-16 user: 2026-12-17: Mac check docket-lqi.11-mac-3 requested at ae00f048: command 5 rerun under the full parallel run.
- 2026-12-16 user: 2026-12-17: docket-lqi.11-mac-3 PASS at ae00f048 (21 passed, 0 failed) on work_mac under the parallel run.
