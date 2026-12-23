---
id: docket-xg4.41
title: "List marks a claimed ticket with an unreadable hold Stalled while the Board shows it Blocked"
type: bug
status: closed
priority: 3
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-20
closed: 2026-12-21
close_reason: "Already fixed on main by pull request 502 (0dba43e4, Shell::ticket_display): the Board and the List both show a claimed ticket with an unreadable hold as Blocked with 'Hold unreadable', at 1198 dark and 658 light on 29730edb (builds/docket-xg4.41/report.md). The unreadable-question case is covered by the checked-in regression; docket-xg4.47 adds the footer count check."
stage: "design"
---

## For you
The Board and the List agree on what a claimed ticket with an unreadable hold or question is.

## Why now
Found by docket-xg4.37.2's build on 2026-12-20: the Board puts such a ticket in Blocked, while the List still marks it Stalled. The footer's stalled count follows the Board.

## Touches
The List's Stalled mark: one shared display-state rule for both views.

## Leaves alone
What counts as stalled for readable tickets.

## How to check
A fixture with a claimed ticket whose hold is unreadable shows the same state on the Board and the List, at 1198 dark and 658 light.

## Risk or cost
Small.

## Visual change
Yes
