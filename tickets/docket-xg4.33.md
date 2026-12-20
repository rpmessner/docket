---
id: docket-xg4.33
title: "Board's Hide Done button looks on while Done cards show"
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
close_reason: "Merged as pull request 439."
stage: "end"
---

## For you
The board's Done toggle reads the way it acts: it doesn't look switched on while Done cards are showing.

## Why now
Seen in docket-xg4.24's design round: 'Hide Done' is blue (active) whenever the Done column is visible, because board_heading passes shown = mode.visible(Closed) as the active state while the label names the next action. It reads as 'Hide Done is on' next to three Done cards.

## Touches
The board heading's Done toggle: its label and active state agree (for example 'Show Done' highlighted when Done shows, or 'Hide Done' highlighted only when Done is hidden).

## Leaves alone
The board's modes and filtering; the Blocked only toggle except to match whatever rule this picks.

## How to check
With Done visible, the toggle doesn't look active under a label that says to hide; clicking it still toggles the column; Blocked only follows the same rule.

## Risk or cost
Small, visual.

## Visual change
Yes

## Notes
