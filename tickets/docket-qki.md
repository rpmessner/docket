---
id: docket-qki
title: "A finished gh failure can be reported as a timeout when the reader is held up past the deadline"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-gsm
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "The pipe reader takes output that is already queued before reporting a timeout, so a finished gh failure is reported as itself after the deadline; a truly pending pipe still times out at 12 s; reproduced and tested without sleeps; gate exits 0. Open: the two-second bound in the CLI graph test needs a clock seam in core."
---

## What happens
Found by the docket-gsm build, 2026-12-14. `crates/docket-platform/src/checkout.rs` (around lines 75-77) checks elapsed time before receiving results that are already queued on the pipe. If the reading thread is descheduled past the 12 s deadline, `TimedOut` wins before the exit status is looked at, so a completed sign-in failure shows as "GitHub timed out".

## What to build
Drain results that are already queued before declaring a timeout; keep the hard deadline for pipes that are truly still pending.

## Acceptance
- [ ] A test with an injected clock: result queued, deadline passed, the real result is reported
- [ ] A truly pending pipe still times out at the deadline
- [ ] Also look at `crates/docket-cli/tests/graph.rs:200-213`, which asserts a two-second wall-clock bound around a fake hc

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
