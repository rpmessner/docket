---
id: docket-bmw
title: "Pull request card: design checklist is too long and its rows are laid out inconsistently"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 221 merged: pull request card summarises its design checklist; fixed tick columns. Gate 0 with 220."
---

## For you

A pull request card's design checklist is shorter and every row is laid out the same way. Today a card with six changes is several screens of "✓ Visual change ✓ Before ✓ After", and the ticks sit beside the name on some rows and on a new line under it on others.

## Why now

You reported it on 2026-12-15 with a screenshot of pull request 218: "the pull request card can get really long and the checklist thing seems to not be consistent, sometimes the checklist is inline sometimes its on a new line".

The cause, from the code (`crates/docket-window/src/pulls/checklist.rs`): each change is a wrapping row with the name and description on the left (capped at 320 px, so long descriptions wrap into a narrow column while the rest of the card is empty) and the three ticks on the right; when both do not fit on one line the ticks wrap underneath. Whether they fit depends on the description's length, so rows differ. And every change is listed in full even when everything passed.

## Touches

The design checklist on pull request cards and rows: how changes are listed when all checks pass, how a change with a problem is shown, and one fixed place for the ticks.

## Leaves alone

What is checked and when Approve is offered. The picture-failure rows and Retry. The pictures themselves and the viewer.

## How to check

Open a pull request with six visual changes that all pass: the checklist takes a few lines, not a screen, and still says how many changes were checked. Open one with a problem: the change with the problem is shown in full, first. Compare rows with short and long descriptions at narrow and wide widths: the ticks are in the same place on every row.

## Risk or cost

Hiding passed rows could hide what was actually checked: the count and a way to expand must stay. Needs your pick between layouts, with pictures, before building.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
