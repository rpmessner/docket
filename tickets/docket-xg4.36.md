---
id: docket-xg4.36
title: "Board's outside-epic tickets show IDs in sans, not the ticket ID font"
type: bug
status: closed
priority: 2
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-19
closed: 2026-12-20
close_reason: "Merged as pull request 442."
stage: "end"
---

## For you
Ticket IDs on the Board read the same everywhere: the outside-epic rows use the same monospace ID style as epic rows.

## Why now
Seen in docket-xg4.28's design round: board::standalone::tiles renders IDs as a plain 11.5 px Div, while board::Project::content uses Theme::ticket_id_cached for epic IDs.

## Touches
The Board's standalone (outside epics) ticket rows' ID text.

## Leaves alone
Everything else on those rows; other views' IDs.

## How to check
Captures at 1198 and 658, dark and light: outside-epic IDs match the epic rows' ID style.

## Risk or cost
Small, visual.

## Visual change
Yes

## Notes
