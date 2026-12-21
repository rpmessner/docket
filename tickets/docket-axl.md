---
id: docket-axl
title: "Waiting on a pull request approval must not create a Your steps entry"
type: bug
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
close_reason: "A hold can wait on a pull request URL with no owner step and retires when pull show sees it merged or closed; owner holds and step create refuse approval wording with the right command in the error. Gate 0 on top of the approval cutover."
---

## What changes for you
When a ticket is only waiting for you to approve a pull request, you see that pull request on the Pull requests tab and nothing else. No extra entry appears under Your steps asking you to mark the same approval done.

## Why now
Owner, 2026-12-14: "i'm seeing a few more 'make you approve a pull request and then also add a your step for making you approve the approval', we really only ever need the pull request approval, right?" Cause found: coordinators record why approved work is not building with a hold that waits on the owner and a reason such as "waiting for your Approve on pull request N". That kind of hold creates an owner step (for example the one named docket-s-hold-docket-kln-...), which he then has to mark done by hand after approving.

## Touches
- `docket hold`: a new wait target, a pull request URL: no owner step is created; the hold clears itself when that pull request is merged or closed; the Go queue shows it as waiting on that pull request
- Holds that wait on the owner, and `docket step create`: refuse text that asks for a pull request approval or merge (the same wording check `question new` has), with an error that names the right command
- The dispatch skill text that tells coordinators how to hold (routed to the skills coordinator)

## Leaves alone
- Real owner steps (things only he can do on a machine)
- Questions, and how Approve itself is recorded
- Holds on tickets, questions and steps

## How to check
Hold a ticket on an open pull request: nothing new under Your steps; the Go queue names the pull request; merging it releases the hold without anyone touching it. Try to hold on the owner with "approve pull request 12" as the reason: refused, with the correct command in the message.

## Risk or cost
A coordinator could word a genuine owner step so that the wording check refuses it; the error must say how to phrase a real step.

## Visual change
No

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
