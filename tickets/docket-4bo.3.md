---
id: docket-4bo.3
title: "How does the remote window talk to the far machine's docket?"
type: decision
status: closed
priority: 2
parent: docket-4bo
blocked_by: ["docket-4bo.1","docket-4bo.2"]
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:grilling"]
created: 2026-12-14
closed: 2026-12-14
close_reason: "Owner chose commands only: snapshot polling plus versioned action commands over hc exec; change signal deferred until measured on the Mac"
---

## Question

Choose the shape: one far docket command per action and per refresh; a long-lived far process that streams state and takes actions over Herdr's connection; or a mix (stream for reads, commands for writes). Decide what the window caches and what it shows while waiting.

## Notes
- 2026-12-14 user: 2026-12-14 owner decision (docket-q-85ac577e6ae27b2f): commands only. The window asks the far docket for a snapshot on a timer and after each action through Herdr's bounded far command; each owner action is one command carrying the version reviewed. A far-side change signal may be added later if refresh feels slow on the real Mac. No pushing far process.
