---
id: docket-lqi.19
title: "macOS R: render fixtures without a desktop"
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
close_reason: "Offscreen fixtures run on macOS: hosted Mac window suite 302 pass, 30 fail (was 87 pass, 327 fail); remaining failures belong to other slices and docket-lqi.22; Linux gate exits 0. Real-screen sharpness and controls remain a hand check on work_mac."
---

M15. Isolated headless fixtures at 1x and 2x on display-free runners. Check dimensions, private exclusive output and restoration after failure. Report unsupported renderers. Never presented as native evidence.

Spec: docs/specs/macos.md. Slice table: builds/docket-lqi.1/report.md (Round 2). Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac; every interactive Mac check is the owner's, asked for as one exact step.
