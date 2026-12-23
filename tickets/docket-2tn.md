---
id: docket-2tn
title: "Results tab: count waiting reviews in the project badge and Decisions total"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-u0h
labels: ["design"]
created: 2026-12-19
closed: 2026-12-23
close_reason: "merged #555 as 70b2c104b9fd0499078314fcd721cf402162e3c4"
stage: "end"
---

## For you
A research result waiting for your review raises the project badge and the Decisions count, like a question does.
## Why now
docket-u0h's ux-critique found a waiting review is easy to miss: only the Results tab shows it (severity 2).
## Touches
The project badge and Decisions total counts in the window.
## Leaves alone
The Results tab itself, review rules, other counts.
## How to check
Report a review on a research ticket: the badge and Decisions total go up by one; Accept it and they drop.
## Risk or cost
Small; double counting if a review is also counted as a question.
## Visual change
Yes
## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
- 2026-12-20 user: 2026-12-21 coordinator: gated and ready at afc48271 (base b6c30477), but publish refused at push: 20 pictures over the 16-picture limit. docket-xg4.38 (Change list) lifts that limit; publish 2tn right after xg4.38 merges, recapturing against the then tip.
