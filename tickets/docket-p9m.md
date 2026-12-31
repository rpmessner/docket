---
id: docket-p9m
title: "Merge strategy for docket-tracked repos"
type: epic
status: open
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:map"]
created: 2026-12-19
closed: null
close_reason: null
---

## For you
A written merge strategy: which branch work targets, when epic or integration branches exist and merge to main, the merge method, and how dependent or conflicting pull requests are ordered.

## Why now
feat/docket-dnc.37.3-split-desk stayed the work branch for five days after its epic closed, leaving main 1,544 commits behind (#416 moves work back). Sibling merges keep sending pull requests back for conflicts, and merge order between pull requests, including across repos, is kept with hand-made holds.

## Touches
Planning only: decision tickets under this map, then a spec and tickets.

## Leaves alone
Code until the spec is approved.

## How to check
The map's destination is reached: a spec you approve and its tickets.

## Risk or cost
Design time; no product change until tickets are approved.

## Visual change
No

## Details
### Destination
A merge-strategy spec (tight-spec format, with its design pack) plus tickets for docket, dispatch and the house rules, covering every docket-tracked repo (owner pick docket-q-9d8edb3df0eb1c8c, A).

### Notes
Skills: grilling, domain-modeling, tight-spec at the end.
Input, not reopened here: skills' merge-types spec (sk-zss, skills docs/specs/merge-types.md) decides who must approve a merge per project type (production, personal, prototyping), and docket-bzn and docket-sux build it. This map decides branches, method, staleness and order. Every verdict rule it adds (approval carried over across a clean tip merge, refusing on an open blocker) goes into the same 'docket pull show' seam and applies to production's Approve.

### Decisions so far
- Where does work land by default (docket-p9m.1): main; a work branch only for changes that must not reach main half-done, named for its epic with an end condition; per-repo release flows allowed.
- GitHub merge features (docket-p9m.6): none replaces ordering on personal repos; merge queue needs an organization; keeping approval across a clean tip merge would be a docket rule.
- Merge friction, 12-12 to 12-19 (docket-p9m.7): 26 conflict send-backs in docket; 68% of merged docket pull requests needed a tip merge; 18 re-approvals cost 51.7 h; 12 rounds were tip-only.
- Which merge method (docket-p9m.3): merge commits for every pull request, records included.
- Branch lifetime (docket-p9m.2): epic branches record epic and end condition; docket check warns at epic close or 3 days behind main; release branches are declared and left to the owner.
- Stale pull requests (docket-p9m.4): behind-only merges as is; a clean tip merge by the coordinator keeps approval (verdict rule); real conflicts take a round and fresh approval.
- Merge order (docket-p9m.5): a ticket dependency, cross-repo allowed, enforced by the merge verdict.

### Not yet specified
None: the frontier is empty. Remaining details (window display of a blocked or carried-over pull request, migrating docket via #416) go into the spec.

### Out of scope

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
- 2026-12-19 user: Owner, 2026-12-19 (docket-q-07c4dc907d74a354): accepted the merge-strategy spec and design pack (docs/specs/merge-strategy.md, docs/specs/merge-strategy.design.md).
- 2026-12-30 user: [instruction a50e832c6f2c] The owner agreed in chat on 2026-12-30 (Backlog grooming, answer "yes"): close docket-p9m.12 without doing it, because foreman does the merging now and the week would measure the old way. Then close the epic docket-p9m, after checking that no other child is open; if one is, leave the epic and tell owner chat (t109n). Reason to record: dropped by the owner, not delivered.
- 2026-12-30 user: [instruction a50e832c6f2c acting] closing p9m.12, then epic
- 2026-12-30 user: [instruction a50e832c6f2c paused] docket refuses: docket-p9m.12 is research (wayfinder:research) and closes only when the owner accepts results in the window; epic docket-p9m left open; told owner chat
