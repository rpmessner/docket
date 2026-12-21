---
id: docket-v2q
title: "Remote window follow-ups"
type: epic
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-18
close_reason: "All tickets closed"
---

## For you
One place on the Board for the far-window work that came after the remote window epic (docket-4bo): the far tab matching Local (docket-21m), pull requests on the far tab (docket-vbl) and the far window fixes (docket-qe3).

## Why now
The owner looked for the far layout work, found no epic for it and thought it was lost; answered docket-q-cf4925eae8b49b49 with a new follow-up epic for the three.

## Touches
Ticket grouping only.

## Leaves alone
The children's builds, approvals, pickup and holds.

## How to check
The Board shows this epic with docket-21m in flight, docket-vbl held and docket-qe3 done.

## Risk or cost
None.

## Visual change
No

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
- 2026-12-17 user: [instruction 916834bb2ce1] Owner (owner-chat, 2026-12-17 ~17:25 UTC): "merged a bunch manually, the remaining ones are conflicts". He merged PRs 296-313 by hand. Three open PRs into feat/docket-dnc.37.3-split-desk now conflict (mergeable CONFLICTING): 302 (docket-v2q.2 far select/copy), 305 (docket-v2q.5 far visual approvals), 306 (docket-v2q.4 far hc PATH). Instruction: bring each up to date with the work branch and resolve the conflicts (likely overlapping far-tab files from 297/300/304), rerun its gates, push, and tell owner-chat t2ct when each is mergeable again. A changed head needs fresh owner approval on the Pull requests screen; do not merge.
