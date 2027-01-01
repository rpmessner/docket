---
id: docket-uba.17.6
title: "Everything in Ready starts right away"
type: feature
status: closed
priority: 2
parent: docket-uba.17
blocked_by: ["docket-uba.17.5"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-30
closed: 2026-12-31
close_reason: "docket-uba.17.6 — Everything in Ready starts right away. PR #750 at 7e8c491a748e8fa9ada9c549d06102b9874f171d. Ready starts are no longer capped or held for overlapping files; the Board drops the slot caption. Review, full gate at four test threads, both legacy slot models, and before/after Board captures passed."
---

## For you
Every ticket you put in Ready starts right away. There is no build limit and no waiting for a slot.

## Why now
You already control how much runs by what you move to Ready. Limits add a second queue that you cannot see on the board.

## Touches
- docket offers foreman every Ready ticket whose blockers are closed, at once, in every project.
- Remove the machine limit, project limits, project priority for slots, and holding a ticket back because another build touches the same files.
- Tickets already waiting for a slot when this lands start instead of getting stuck.
- Cards no longer say they are waiting for a slot.

## Leaves alone
- Dependencies: a blocked ticket still waits for its blockers.
- Waits, stops, questions, reviews and merge approval.
- The commands and saved history. The next ticket deletes them.

## How to check
- In a scratch setup with a stand-in foreman, put ten unrelated tickets in Ready across two projects. All ten are offered, once each.
- One blocked by another is offered only after its blocker closes.
- Two that touch the same files are both offered.
- Restart docket's connection midway. Nothing is offered twice.
- A failed run is still not offered again until you move the ticket back to Ready.

## Risk or cost
High if ten heavy builds start together: the computer slows down. Moving fewer tickets to Ready is the only brake. Clashing edits show up at merge.

## Visual change
Specified
> yes, we can have the launch chat be a button in the projects menu next to pin, we can just get rid fo build limits entirely since that can just be metered by what's in a 'go' lane, and checkins can go away completely, along w/ the underlying code

## Details
Rules to keep: a ticket has at most one live run; a blocked, stopped or waiting ticket is never offered; an offer survives a restart without repeating. Keep the messages foreman receives the same shape, so foreman needs no matching release. Design: docs/specs/window-frame.md. The owner picked this layout from three clickable mockups and approved the final mockup in chat on 2026-12-30, so do not file a design question.
