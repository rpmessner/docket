---
id: docket-dnc.30.3
title: "Wake the coordinator when a go ticket becomes ready or a pull request merges"
type: task
status: closed
priority: 2
parent: docket-dnc.30
blocked_by: ["docket-dnc.30.1"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Merged in pull request 54."
---

## What to build
Glue outside docket's core, per decision 22b: when a go ticket becomes ready, or a pull request in a configured repo merges, the coordinator terminal gets a fixed-form notice (ids only), so it can pick up work, close tickets and update installs.

## Acceptance
- [ ] Marking a ready ticket go, or a blocker closing, produces one notice to the registered coordinator terminal
- [ ] A merge on GitHub produces one notice naming the repo and number
- [ ] No coordinator registered, or Herdr absent: nothing breaks and nothing is lost (the next wake reads the queue)
- [ ] Notices carry ids only, never free text

## Notes
- 2026-12-13 user: Decision (Ryan, question docket-q-88cb5775a9e6d011, 2026-12-13): the docket window notices merges while it is open; no background service.
