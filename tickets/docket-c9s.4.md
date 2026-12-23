---
id: docket-c9s.4
title: "Open the build session from a ticket card while it is building"
type: feature
status: closed
priority: 2
parent: docket-c9s
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-20
closed: 2026-12-23
close_reason: "merged #553 as a7509466448b08a98c5d63950a2baaa8b5ace0ac"
stage: "end"
---

## For you
A ticket card whose ticket is being built has a control that takes you to its build session in Herdr.

## Why now
Owner, 2026-12-20: he wants to open the build session from a given ticket card when it is in the building phase. Today he has to find the build by its space name in the Herdr sidebar, and those names do not always carry the ticket id (see sk-dlo).

## Touches
Ticket cards in the window. The build terminal is found by its ticket=<id> label in Herdr; the window already focuses a terminal for issue chats (crates/docket-window/src/issue_chat.rs focus) and for coordinators.

## Leaves alone
Herdr itself, build labels, and cards for tickets that are not building.

## How to check
With a live build for a ticket, its card shows the control and pressing it focuses that build terminal in Herdr. A ticket with no live build shows no control. If the build ended between drawing and pressing, the card says so instead of failing silently. Docket still works with Herdr not running.

## Risk or cost
Small to medium. Which cards get the control (board, Work approvals, graph, reader) and builds on another machine need settling in the design round.

## Visual change
Yes
