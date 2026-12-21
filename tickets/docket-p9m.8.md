---
id: docket-p9m.8
title: "Carry approval across a clean tip merge"
type: task
status: closed
priority: 2
parent: docket-p9m
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 420."
stage: "end"
---

## For you
After a sibling merge, a pull request you approved keeps your approval when the only change is a clean merge of the new tip, so you don't approve it twice.

## Why now
Merge-strategy spec (docs/specs/merge-strategy.md, design pack beside it), accepted in docket-q-07c4dc907d74a354; breakdown approved in docket-q-d8480292c2152481.

## Touches
docket's merge verdict (docket-core) and docket pull show: a pure carry function over the commit graph, a new reason approval_carried with approved_head.

## Leaves alone
Blockers, branch warnings, the window, the guards (skills and dotfiles tickets follow).

## How to check
docket pull show --json returns approved true, reason approval_carried, approved_head A after a clean tip merge; each 'No carry' case in the spec returns stale.

## Risk or cost
High: this is the merge verdict. Production answers stay byte for byte except the new reason.

## Visual change
No

## Details
Spec decisions 9, 12, 13 (approval_carried only), 14 steps 3-4 and 17; the 'A pull request after main moves' table; acceptance checks Carry and No carry. Every commit from A to H must be a clean tip merge: two parents, first parent the previous commit, second parent on the base's first-parent line, tree equal to git's default three-way merge (no conflict, no local merge driver). Pictures block the carry when the ticket is visual and the merge changed a path the pull request itself changes. Carries merge-types' review-clean evidence the same way. Test seam: temporary git repos in docket-core tests, one per table row and no-carry case; CLI tests with the fake gh. Interfaces: produces reason approval_carried and field approved_head for docket-p9m's skills and dotfiles tickets.

## Notes
- 2026-12-19 user: Coordinator, 2026-12-19: dependants in other repos: dotfiles dot-i65 (hook accepts approval_carried) and skills sk-czw (tip-merge command, approved accepts the reason). Tell both coordinators when this merges, with the final approved_head shape.
