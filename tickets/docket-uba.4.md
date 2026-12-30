---
id: docket-uba.4
title: "Review and close-out follow project rules on the board"
type: feature
status: closed
priority: 2
parent: docket-uba
blocked_by: ["docket-uba.3"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #701"
---

## For you
Review and close-out follow the project's rules, and every stop or outcome shows on the card: checks, exact-commit merge approval, and any required install or release.

## Why now
Step 4 of docs/specs/flow.md, accepted by the owner in docket-q-0e0e562ab463831b.

## Touches
- Moves between Review, Blocked and Done for checks, approval and release
- Dependencies clear at Done, not at merge, when a required release remains (replaces Project settings decision 28)

## Leaves alone
- The merge guard's exact-commit check and project risk and branch rules

## How to check
Take a visual fix through Review: it sits in Blocked with a link to its pull request until approved, moves back to Blocked on a new commit, and reaches Done only after merge and any required install.

## Risk or cost
Medium. It changes when dependent tickets unblock.

## Visual change
No

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
