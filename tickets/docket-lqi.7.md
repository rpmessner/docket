---
id: docket-lqi.7
title: "macOS F: read protected content"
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
closed: 2026-12-14
close_reason: "Protected reads on macOS: all protected_reads tests pass on the hosted Mac; window suite 314 pass, 21 fail (was 30); Linux gate 0. Hand check of opening documents on work_mac remains."
---

M7. Descriptor-relative reads. Test link swaps and FIFOs; owner verifies allowed file and browser launches.

Spec: docs/specs/macos.md. Slice table: builds/docket-lqi.1/report.md (Round 2). Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac; every interactive Mac check is the owner's, asked for as one exact step.
