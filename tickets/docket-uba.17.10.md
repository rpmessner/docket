---
id: docket-uba.17.10
title: "Start a whole epic from the epic menu"
type: feature
status: closed
priority: 2
parent: docket-uba.17
blocked_by: ["docket-uba.17.3"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-30
closed: 2026-12-31
close_reason: "PR https://github.com/rpmessner/docket/pull/726 adds Move all to Ready (N) to each epic in the epic menu. Before and after pictures are in the PR. The full gate passed at b11597b50; no live builds were launched."
---

## For you
Each epic in the epic menu has a Move all to Ready button, so you can start a whole epic in one click instead of dragging every ticket.

## Why now
Epics are not cards on the board. Starting the window frame epic on 2026-12-30 meant finding it in a long menu and dragging its tickets one by one.

## Touches
- A Move all to Ready button beside each epic in the epic menu that still has tickets in Backlog, with the number it will move.
- It does what dragging each ticket does: tickets with nothing in the way go to Ready, and tickets waiting on another go to Blocked and start by themselves when that one is done.
- A short message afterwards, such as 2 moved to Ready, 6 waiting on other tickets.

## Leaves alone
- Dragging single tickets, and tickets that have already left Backlog.
- Decision tickets, which are never built.
- Who may start work: only the owner, from the window.

## How to check
- On an epic with eight Backlog tickets, two of them unblocked, one click puts two in Ready and six in Blocked. Closing a blocker moves its ticket to Ready.
- An epic with nothing in Backlog has no button.
- If one ticket cannot move, the others still do, and the message names the one that did not and why.
- Two quick clicks move each ticket once.
- The button works by keyboard and does not also pick the epic as the filter.

## Risk or cost
Small. One click can start many builds, which is why the button shows the number first.

## Visual change
Specified
> I can't just drag the epic over?
> yea crete tickets around all the little UI issues we find for the time bieng

## Details
The owner agreed in chat on 2026-12-30 to a Move all to Ready button beside each epic in the new epic menu. Design of that menu: docs/specs/window-frame.md. Do not file a design question.
