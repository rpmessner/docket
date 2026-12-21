---
id: docket-p9m.19.2
title: "Collisions: reserve exact paths when granting a slot"
type: feature
status: closed
priority: 2
parent: docket-p9m.19
blocked_by: ["docket-p9m.19.1"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 471."
stage: "end"
---

## For you
When enforcement is switched on, a ticket that would edit the same file as work in flight waits without using a slot, and other work gets the slot.

## Why now
Spec docs/specs/collision.md and its design pack (PR #459), approved in docket-q-18b3fc71b94b6f2b; breakdown approved in docket-q-6a572343102545e9. Full slice in builds/docket-p9m.19/report.md. (slice B).

## Touches
Both rank passes use the verdict; a grant claims its paths under the existing lock and carries them through launch, stop and PR handoff; one redemption per grant with safe recovery; the coordinator's capacity diagnostic names blockers. Enforcement stays off in real projects until the pilot review.

## Leaves alone
Tickets, holds, merge policy and the merge verdict.

## How to check
An exact or unknown blocker uses no capacity and the next disjoint candidate runs. Two readers or two redeemers can't win the same claim. A changed path, target or unreadable roster revokes an unused grant without a lapse penalty. An uncertain launch keeps the claim; a definite failure releases only the unused one. An inactive overlapping pair finishes one at a time, never for new work or unknown claims. Stop frees the slot, not unpublished edits; PR handoff has no gap. Merge verdict tests are unchanged.

## Risk or cost
High: the slot lifecycle.

## Visual change
No

## Details
Interfaces: consumes CollisionVerdict; produces AdmissionGrant, RedeemGrant and launch and release facts for dispatch and the formal check, plus a local mode setting for the pilot.
