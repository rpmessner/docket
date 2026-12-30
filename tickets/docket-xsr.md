---
id: docket-xsr
title: "Foreman connects to docket through one command"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-27
closed: 2026-12-28
close_reason: "Merged in #656: docket connect, the lasting connection foreman uses to run builds"
---

## For you
Foreman and docket talk over one connection with six kinds of message, so no scripts are needed between them.

## Why now
You asked for the interface to be designed so agents don't glue the two together with scripts. The new foreman has started building and will need it next.

## Touches
A new `docket connect` command, its message types in `docket-wire`, and how docket records a run, counts its slot and shows its stage.

## Leaves alone
How you approve tickets, answer questions and approve pull requests. Herdr. Builds already on the old route.

## How to check
Approve a small ticket with no coordinator open. It starts, asks one question, gets your answer, waits for your Approve, merges and closes.

## Risk or cost
Medium. It decides when work starts and carries merge approvals, so the merge checks apply. Restarting either side must never start a ticket twice or lose an answer.

## Visual change
No

## Details
Spec: docs/specs/foreman.md. Foreman's side belongs to fm-2hj in the foreman repo.

- [ ] Message types, `docket connect --schema` and recorded conversations
- [ ] `hello`, acknowledgements and repeats, with reconnecting tested in every state
- [ ] The run's states as a table in `docket-fsm`
- [ ] `start` from the existing approval, blocker, pause and slot rules, moved behind this interface and not copied
- [ ] `ask` and `answer` on the existing questions, picture picks and pull request approvals
- [ ] `finish` closes the ticket or leaves it open, and frees the slot

## Notes
- 2026-12-27 docket: Backlog: Deferred by request
- 2026-12-27 user: [instruction b5dbe21eb9d3] The owner accepted the design in docs/specs/foreman.md (docket-q-b711fb46747610ed). The file is new and uncommitted in the main checkout: commit it with the first pull request for this ticket. Do not start until the ticket itself has the owner's Go. When it does, begin with the message types, docket connect --schema and the recorded conversations, because foreman (t807, fm-2hj) tests against those. Build it with the two short guides.
- 2026-12-27 user: [instruction b5dbe21eb9d3 acting] starting xsr on the new guides; spec copied into the worktree
