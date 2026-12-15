---
id: docket-dnc.37.4
title: "Split desk: Pull requests in the decision pane; each pane keeps its place"
type: task
status: closed
priority: 2
parent: docket-dnc.37
blocked_by: ["docket-dnc.37.3"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-14
close_reason: "Audit on the integration branch: decision views and Approve already delivered; fixed Graph and Timeline losing their place across ticket tabs; four rendered tests; gate exit 0 with RUST_TEST_THREADS=4"
---

## What to build
Slice 3 of concept B.

## Acceptance
- [ ] The decision pane switches between Questions and Pull requests; the pull request card opens within it
- [ ] Each pane keeps its scroll position and selection when the other changes, and across switching the decision pane's view
- [ ] Approve and its receipt behave as today
