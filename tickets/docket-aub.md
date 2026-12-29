---
id: docket-aub
title: "Wayfinder: a home page that shows what's building, on deck and blocked"
type: epic
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-aig"]
supersedes: []
discovered_from: null
labels: ["wayfinder:map"]
created: 2026-12-26
closed: 2026-12-26
close_reason: "Planned and handed to docket-boo: spec docs/specs/home.md and design pack merged in PR #617; breakdown docket-boo.1-.13 filed (docket-q-0ef0f70a6ef8a409); records in PR #618"
---

## For you
An approved spec, with a mockup you picked, for docket's home page. One look at a project, or at all projects, tells you what's building, what's on deck, what's blocked and how each epic and standalone ticket is doing. Nothing is built from this map.

## Why now
Owner, 2026-12-26: "a better view, or a reorganization fo the existing views that can help present the information of *what's building*, *what's on deck*, *what's being blocked* and overall status of the epics and standalone work being done that will be the kind of 'home page' (board now) you see in a project or all projects views; this supercedes the accordion in board prompt". On 2026-12-25 the owner asked in chat several times whether work was stalled, because the window did not answer it.

## Touches
Planning only: decisions, research, mockups, then one spec and design pack.

## Leaves alone
All code. How ticket states, holds and build slots are recorded. The Decisions tabs.

## How to check
The owner approves the spec and has picked a mockup, for one project and for all projects. The spec names where every fact on the page comes from.

## Risk or cost
Planning time. The Board has been redesigned several times this month, so the spec must say which earlier picks it keeps and which it replaces.

## Visual change
No

## Details

### Destination
An approved spec and design pack for docket's home page, ready to split into build tickets.
### Map notes
Domain: docket window (Board, List, Graph, Timeline, Backlog), build slots, holds. Skills to use: grilling, domain-modeling, prototype, ux-critique, design-pack.

What the window does today (read from code and README, 2026-12-26):
- The Board is the first ticket tab. With three or more epics it opens on an epic map: one row per epic with a count per state, grouped Active, Cross-blocked, Idle, Outside epics, Finished.
- To see which tickets are building, you open an epic. Its lanes are Blocked, Ready and Building, with Slot wait and Stalled when they have cards, and a Coordinator handoff shelf below.
- Standalone work shows at most three tickets by name, under Outside epics.
- The order in which docket will start waiting work is worked out in `docket-core` (`slots/rank.rs`) and by `docket capacity --json`; hold reasons come from `docket ready --go`.
- All projects shows the same views grouped by project.

Earlier owner picks this may keep or replace: the five status words (docs/specs/status-vocabulary.md), Board section order and compact Finished (docket-xg4.28), the Slot wait lane (docket-xg4.37.1), the Coordinator handoff shelf (docket-xg4.44), moving a whole epic to Backlog from its Board row (docket-ys4).

Related: docket-aig (rethink "stalled" and show the queue separately), docket-q9m.3 and docket-q9m.4 (commands for the Go queue and stopped builds), docket-gi0 (factory stage view in Graph).

The "accordion in board" prompt the owner says this replaces was not found in docket records or recent agent sessions on 2026-12-26. The owner agreed to treat it as dropped.

### Decisions so far
Round 1, all ten recommendations accepted (docket-q-dbb233d3e8d8656d, 2026-12-26):
- Planning ends with an approved spec and a picked mockup, before any build.
- The page replaces the Board as the first tab. List, Graph, Timeline and Backlog stay; opening an epic still shows its tickets in lanes.
- The work comes first: building, then on deck, then blocked. Epics and standalone work sit below.
- On deck is approved work that could start next, in the order docket would start it. Unapproved tickets are only a count that links to Work approvals.
- Blocked is grouped by what it waits for (the owner, another ticket, a date or machine, something broken), with a reason on every row. This also settles docket-aig.
- Each epic gets one line with progress, what is moving and what holds it. Standalone tickets are listed by name.
- All projects uses the same page with work mixed together and labelled by project; the epics part stays grouped by project.
- Decisions stay in the Decisions tabs; the page shows a count and a link.
- A short "landed recently" list closes the page.
- The accordion idea is dropped and is not carried into the mockups.

### Not yet specified
- Whether anything the page needs must be recorded first, and in which project (after the research).
- How to split the build once a layout is picked.

### Out of scope
- Changing how docket picks the next build.
- The Decisions tabs.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
- 2026-12-26 user: Rounds 1 to 3 and the layout pick (B: Lanes) are answered; nothing is left under Not yet specified. Spec: docs/specs/home.md. Design pack: docs/specs/home.design.md. Both wait for the owner and are not committed yet.
- 2026-12-26 user: [instruction ab7527e8cc16] Close the answered planning tickets docket-aub.2, docket-aub.3, docket-aub.4 and docket-aub.5, those still open; each has its resolution in its notes (answers: docket-q-ba5d387fc89e62c5, docket-q-60d972c9905a2085, docket-q-0d98a4b4cf0e6ddf). Keep docket-aub open: its spec waits for the owner on docket-q-db6e47c0565b684f. Do not publish or build from docs/specs/home.md or docs/specs/home.design.md until that is approved.
- 2026-12-26 user: [instruction ab7527e8cc16 acting] closing aub.2-.5 per their notes
- 2026-12-26 user: [instruction ab7527e8cc16 done] docket-aub.2-.5 closed with their answers; docket-aub stays open for docket-q-db6e47c0565b684f; docket check valid
- 2026-12-26 user: [instruction 19ce17a6dffe] Publish the approved planning documents in a docs pull request, documents only: docs/specs/home.md and docs/specs/home.design.md (approved in docket-q-db6e47c0565b684f), both uncommitted in the main checkout. Do not build anything from them and do not split them into tickets: the map session is doing that, with a separate question to the owner. Keep docket-aub open until those tickets are filed.
- 2026-12-26 user: [instruction 19ce17a6dffe acting] docs PR for home spec
- 2026-12-26 user: [instruction 19ce17a6dffe done] PR #617 opened: docs/specs/home.md and home.design.md only, documents unchanged; nothing built or split; docket-aub open
- 2026-12-26 user: Broken into tickets under docket-boo, in Backlog (docket-q-0ef0f70a6ef8a409): docket-boo.1 to .13 and skills sk-xr6.117. Plan: builds/docket-aub/plan.md.
- 2026-12-26 user: [instruction 21b3a626c0c9] The breakdown is filed (docket-q-0ef0f70a6ef8a409): epic docket-boo with docket-boo.1 to .13, all in Backlog, and skills sk-xr6.117. Commit the new ticket records and builds/docket-aub/plan.md with the usual records commit, then close docket-aub as planned and handed to docket-boo once the docs pull request for docs/specs/home.md is merged. Start nothing under docket-boo until the owner approves it.
- 2026-12-26 user: [instruction 21b3a626c0c9 acting] records PR then close docket-aub
- 2026-12-26 user: [instruction 21b3a626c0c9 done] records PR #618 (tickets + builds incl. builds/docket-aub/plan.md); docket-aub closed after #617 merged; nothing started under docket-boo
