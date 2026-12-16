---
id: docket-akf
title: "The four basic questions: what needs me, what is approved and moving, what is stuck, what is finished"
type: epic
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "All five children closed and merged; the README was updated in docket-akf.1 (the four questions the window answers, action names, Building versus live turns). The colour changes made under this epic are being revisited in docket-jei at the owner request."
---

## Why
Owner, 2026-12-14: "these are the basic fundamental interactions, we need to get these right". In one day the window failed him on each of the four things it exists to answer:

1. What needs a decision from me? A ticket filed for his approval never appeared on the Go tab (docket-s2p).
2. What have I approved, and is it moving? Built work waiting for his trial looked like approved work nobody was building (docket-fow); a build whose turn had ended still counted as building (docket-cl2).
3. What is finished? An epic with all 28 children closed stayed open with nothing saying so (docket-b1a).
4. What do the words mean? The Go tab lists things that are not Go; Ready and project each mean two things (design critique, points 1 to 3).

## Destination
At any moment the owner can read off the window, without hunting and without asking the coordinator: what waits on him, what is approved and moving, what is approved and not moving and why, and what is finished. Every ticket is in exactly one of those, and the window, the command line and the coordinator's checks agree.

## Shape of the work
- The four tickets above, built in parallel.
- A vocabulary and Go tab pass: one word per thing, the tab named for what the owner does there. Needs an owner decision on the words before building.
- A walk through the whole loop with made-up data as the acceptance: file a ticket, see it wait on him, approve it, see it build, see it wait for his trial, confirm, see the epic finish.

## Out of scope
Visual polish from the critique that is not about these four questions (colours, gutters, filters); the remote window.

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
- 2026-12-14 user: 2026-12-14 owner: asking for approval through a step instead of a decision is itself a gap (see docket-s2p note). The vocabulary pass must also settle what the owner is asked for and where: answer a question, do a step, approve work, approve a pull request are four mechanisms today; he sees them as one thing, a decision waiting on him, except steps, which are things only he can do with his hands.
