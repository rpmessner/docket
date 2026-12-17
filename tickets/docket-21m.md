---
id: docket-21m
title: "Another machine's tab should look the same as the local tab"
type: bug
status: closed
priority: 2
parent: docket-v2q
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: 2026-12-17
close_reason: "Merged as pull request 297 (owner approved at 580f4853)."
---

## For you

Make the screen you see after selecting another machine in the machine strip match the local tab's layout. On 2026-12-17 you started the coordinator on work_mac from this window and it connected, but its layout is much different from the local tab. Same panes, same order, same controls where they apply; anything that cannot work across machines is shown disabled with a reason, not left out.

## How to check

Side-by-side captures at 658 and 1198 of the local tab and another machine's tab with the same made-up projects show the same layout. The differences that remain are listed, each with its reason.

## Visual change

Specified
> I've connected, but the layout is much different than on the local tab, i'd rather it look the same

## Notes
- 2026-12-16 docket: Backlog: Deferred by request
- 2026-12-17 user: [instruction b520e04d8055] Owner answered docket-q-cf4925eae8b49b49 (2026-12-17 05:35Z): pick 'New follow-up epic for the three'. Target: docket-21m (in progress), docket-vbl (open, held) and docket-qe3 (closed since, PR 284). Change: create one epic for the far-window follow-ups after docket-4bo (for example 'Remote window follow-ups') and set it as parent of 21m and vbl; also parent qe3 if a closed child is fine, so the epic shows its history. Constraints: keep 21m's build, approval and pickup state, and vbl's hold, unchanged by the regroup (check that a Backlog epic does not drop or alter their Go); publish the epic's record before 21m's pull request needs it, since publish refuses a ticket whose parent is missing on the base (the 8i6.1 lesson; sk-r1n).
