---
id: docket-gjv
title: "Window test coordinator_controls fails with \"Text file busy\" under default test threads on a loaded machine"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-dnc.44
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Cause was the copied runner binary; fixed by 971689c already on the integration branch (6 of 20 failures with the old copy, 0 of 35 on the base); thread advice removed from docs/coordinator.md; default-thread gate exits 0"
---

## What happens
The window test `wake::coordinator_controls` fails with "Text file busy" when the suite runs with default test threads on a loaded machine. Coordinators work around it with `RUST_TEST_THREADS=4`. Recorded in builds/docket-dnc.44/handover.md.

## Acceptance
- [ ] Reproduced under default threads with load, and the cause named (likely a helper executable written and run by parallel tests)
- [ ] The gate passes under default threads; the `RUST_TEST_THREADS=4` advice is removed from docs/coordinator.md
