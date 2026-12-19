---
id: docket-oqc
title: "A wayfinder:map ticket itself gets pickup 'map', not waiting_for_slot"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-odc","docket-pvj"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 401."
stage: "end"
---

## For you
`docket ready --go --json` gives a map's children pickup 'map', but the map ticket (labelled wayfinder:map, worked in an owner chat) shows 'waiting_for_slot'. The coordinator then gets a new ready notice for it each time a slot frees and could launch it as a build.
## How to check
A Go ticket labelled wayfinder:map gets pickup 'map' (no ready notice, never counted as waiting for a slot); its children keep 'map'; an unlabelled Go ticket is unchanged.
## Visual change
No

## Notes
- 2026-12-19 docket: Reported by the skills coordinator from skills map sk-52z.
- 2026-12-19 docket: Backlog: Created without an approved epic
