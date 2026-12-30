---
id: docket-iia
title: "Settle one plain kanban flow, with no hidden states"
type: decision
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Flow written in docs/specs/flow.md (#688); owner accepted it in docket-q-0e0e562ab463831b; build tickets filed under epic docket-uba"
---

## For you
Every ticket is in one column you can see, and the column is the whole truth. No approvals, pauses or holds behind it.

## Why now
The owner, in chat on 2026-12-29: "i feel like the flow is wrong; and it keeps getting tickets missed". "tickets should all start in the backlog and there shoulnd't be any 'go' decisions at all, just file tickets and have them start in teh backlog column". "there shouldnt' be any hidden states or differences between paused or backlogged or anything, just the kanban states, also the way they're gropued sometimes under epics, sometimes not is confusing". "the way the settings work between those flows needs more thought".

## Touches
A written decision on the columns, what moves a card between them, what epics do, and which moves project settings control. No code.

## Leaves alone
Everything as built, until the owner accepts the new flow and the build tickets.

## How to check
The owner can say where any ticket is and what moves it next by looking at its column alone.

## Risk or cost
Talk only. Building it would replace Go marks, pauses, holds as a state and inherited epic approval, and would change Home, Triage and Backlog, some of which are new this week.

## Visual change
No

## Details
What exists on origin/main today (read 2026-12-29):
- Stored on the ticket: open, in_progress, backlog (deferred), closed.
- Beside it: a Go mark, direct or inherited from an epic; a pause, direct or from an epic; a hold with nine kinds of wait; blockers; the design pick; open questions, steps and pull requests; the slot queue and grant; the First list; priority 0 to 4; project order.
- Worked out from those: 14 pickup values (`docket-core/src/pickup.rs`) and 7 shown states (`docket-core/src/ticket_state.rs`), by the first match in the ordered table in `docs/specs/home.md` decision 3.

Related: `docs/specs/home.md`, `docs/specs/triage.md`, `docs/specs/project-settings.md`, `docs/specs/foreman.md`.

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
