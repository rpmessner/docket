---
id: docket-3gh
title: "Window's Go ledger shows map work as Map, not 'Nothing is working on this'"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-19
closed: 2026-12-20
close_reason: "Merged as pull request 447."
stage: "end"
---

## For you
After docket-odc, `docket stalled` accounts wayfinder map work as kind `map`, naming its map. But the window's Go ledger still shows such tickets as 'Nothing is working on this' and Stuck. Show them as map work, naming the map.
## Why now
Follow-up from docket-odc, which kept the window unchanged because changing it is a visible change.
## Touches
The window's Go ledger rows and their copy.
## Leaves alone
Accounting in docket-core (done in docket-odc); other ledger rows.
## How to check
A Go wayfinder:research ticket under a map shows in the ledger as map work with the map's name, not as Stuck.
## Risk or cost
Low; needs a picture round.
## Visual change
Yes

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
