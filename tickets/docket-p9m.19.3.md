---
id: docket-p9m.19.3
title: "Collisions: formal check of the grant and handoff rules"
type: task
status: closed
priority: 2
parent: docket-p9m.19
blocked_by: ["docket-p9m.19.2","sk-xr6.34"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-21
close_reason: "Formal check of the collision grant and handoff rules merged as pull request 505 (verify-collisions skill; the smallest search runs in the gate). Its two findings wait on the owner question docket-q-bba744988f7e7f6d."
---

## For you
A repo-local check proves the slot rules hold in the built code: no two active grants for the same path, no gap at PR handoff, one redemption per grant.

## Why now
Spec docs/specs/collision.md and its design pack (PR #459), approved in docket-q-18b3fc71b94b6f2b; breakdown approved in docket-q-6a572343102545e9. Full slice in builds/docket-p9m.19/report.md. (slice D; the design pack recommends a formal check).

## Touches
You start create-formal-verification-skill on the built admission and launch code; it leaves a verify skill in the repo.

## Leaves alone
UI and merge policy.

## How to check
Concurrent reads can't issue two active same-target grants for one path; stopped-to-PR handoff opens no gap; a competing launcher and an interrupted launch keep one redemption; a stale unused grant doesn't start; the check fails on a mutation that skips the claim or drops it before handoff.

## Risk or cost
Medium.

## Visual change
No

## Notes
- 2026-12-21 user: Formal check in PR #505: verify-collisions skill, exhaustive search through read_with_collisions. Exclusion and one-redemption hold in all 8 bounds; 3 seeded bugs caught. Two known gaps pinned, not fixed: (1) an unknown footprint is never granted under enforcement (AdmissionGrant::checked needs Clear; decision 3 says it may start alone); (2) a late launch-failed after an unobserved run, plus a capacity read with Git evidence older than the edits, grants an overlap.
