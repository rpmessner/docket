---
id: docket-p9m.19.1
title: "Collisions: record the verdict without changing grants"
type: feature
status: closed
priority: 2
parent: docket-p9m.19
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 467."
stage: "end"
---

## For you
Docket notes, next to each grant, whether the ticket would edit files that a build in flight or an open pull request already touches. Nothing about who gets a slot changes yet.

## Why now
Spec docs/specs/collision.md and its design pack (PR #459), approved in docket-q-18b3fc71b94b6f2b; breakdown approved in docket-q-6a572343102545e9. Full slice in builds/docket-p9m.19/report.md. (slice A).

## Touches
Optional Paths: lists under a ticket's Touches; footprints of builds in flight (committed, staged, unstaged and untracked edits) and of open pull requests at their pinned head; a pure verdict (clear, exact overlap, unknown footprint, unavailable roster) scored before rank; observations in the existing wait history.

## Leaves alone
Grants, rank, holds, tickets and the merge verdict. Nothing is fetched under the machine lock.

## How to check
A #423/#429-style candidate reports its overlap; a different repo or target stays clear. Tests cover literal paths, case, both names of a rename, deleted and record paths, dirty worktrees, unlinked drafts, excluding its own PR, unknown footprint versus a missing roster, and a newer PR head invalidating cached data. The finishing allowance only suppresses an inactive sibling's known same-path blocker. Legacy history still reads, and the fixture's actual grants don't change.

## Risk or cost
Medium: new reads inside the capacity path, with no behavior change.

## Visual change
No

## Details
Interfaces: produces CollisionInput, CollisionVerdict and CollisionObservation, used by the reservation and pilot tickets.
