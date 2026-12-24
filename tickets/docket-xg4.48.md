---
id: docket-xg4.48
title: "Graph shows Backlog tickets as red Blocked"
type: bug
status: closed
priority: 1
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-23
closed: 2026-12-23
close_reason: "merged #565 as 5f2d345faf8759fa1824e13ae9b5e8b0cd48c7c8"
stage: "end"
---

## For you
On the Graph, a Backlog ticket looks muted and says Backlog. Red is kept for real blockers and holds, so an epic full of deferred tickets no longer looks blocked.

## Why now
Owner, 2026-12-23, from the Mac: in the Graph view, an epic showed many red tickets with no blockers. In one epic, 10 of 14 open tickets were deferred with no `blocked_by`, and all 10 were red. Expected, in his words: "Backlog tickets look muted and say Backlog, and red is only for real blockers or holds."

Cause, confirmed in the source on main: `eligibility_with_parent` in `crates/docket-core/src/graph.rs` falls through to `State::Blocked` for any backlogged ticket (`ticket.is_backlogged()`), and the theme paints Blocked red. The legend in `crates/docket-window/src/theme.rs` already says Muted means "Backlog, draft and inactive work".

## Touches
`crates/docket-core/src/graph.rs` (a Backlog state, or an equivalent, separate from Blocked) and the Graph's colour and label for it in `crates/docket-window`.

## Leaves alone
Blocked for real blockers, closed parents and owner holds; the Board and other views' Backlog handling.

## How to check
- A test: a backlogged ticket with no `blocked_by` reads as Backlog, not Blocked, and a backlogged ticket with an open blocker still shows its blocker.
- On the Graph, a deferred ticket is muted and labelled Backlog, matching the legend; a ticket with an open blocker is still red.

## Risk or cost
Small; other readers of `State` (filters and counts) must handle the new state.

## Visual change
Yes
