---
id: docket-fow
title: "Built work waiting for the owner to try it looks like approved work nobody is building"
type: bug
status: closed
priority: 2
parent: docket-akf
blocked_by: []
related: ["docket-cl2"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "A ticket waiting for the owner to try it reads waiting_on_you with the instruction in ready --go, the Board, Go Approved and the ticket reader, with Done and Cannot do inline; a hold with no wait target is stalled after one hour; gate exits 0 on the integration tip. Open: owner trial after install; existing prose holds are re-filed by coordinators."
---

## What happens
Owner, 2026-12-14: "are you stalled? ... i see two tickets marked go right now for docket and nothing building". docket-r1l and docket-eol were built, merged and installed; they stayed open for his trial under a coordinator hold with a prose reason and no question. In the window they read as Go with nothing building, and `docket stalled` accounted them as held, so nothing said the next move was his, and the coordinator ended its turn.

## What to build
- A state of its own for "built, waiting for the owner to try it": set at close-out with the try-it text, shown in the window as waiting on you with those steps and an answer control, not under Go/Ready.
- `docket stalled` (and so the Stop hook) reports a hold that does not wait on the owner, a ticket or a time and is older than a threshold as not accounted, with the hold reason. Today only the dispatch script go-state.py notices such holds.

## Acceptance
- [ ] A merged-and-installed ticket awaiting trial is listed under what waits on the owner in the window and in `ready --go --json`, never as idle Go
- [ ] `stalled --json` flags an aged hold with no wait target; tested
- [ ] Spec updated

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
