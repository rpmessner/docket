---
id: docket-of9
title: "Pull approval 2: switch Approve and both merge guards to the one record together"
type: task
status: closed
priority: 2
parent: null
blocked_by: ["docket-uj3"]
related: ["docket-w6z"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Cutover done 2026-12-14: Approve writes the single v1 record; docket 7e7fbd3 installed; dotfiles (340c442) and skills (4340325) guards activated and read docket pull show; comparison against the live paths exit 0 with 0 discrepancies. First real approved merge under the new record still to be observed. Follow-up: far read-only approvals still read legacy history (before docket-4bo.12)."
---

## What
Approve writes the one record once; the window and notices refer to pull requests by URL; the shared Python hook, the pi guard and the verify-merge comparison move in the same step. Watched repos become mergeable by agents only when the exact-version tests pass identically on both guards.

## Acceptance
- [ ] Concurrent clicks publish once; old open pull requests ask again; Send back stays separate; no writes into a watched checkout; the approval-question check stays
- [ ] Zero mismatches in verify-merge across positive and negative cases, including a racing push, empty error output and duplicate pins
- [ ] Merges are paused during the cutover; watched repos stay refused until parity is shown

## Blockers
Slice 1, and coordinated releases in dotfiles and skills.

Spec: docs/specs/pull-approval.md (docket-w6z; owner decisions docket-q-88a102cd1dc3aebb, docket-q-cf8903288794d3be, docket-q-0aaf023751e6a369). Security-relevant: nothing may let a merge through without the owner's Approve for that exact pull request and version.

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
