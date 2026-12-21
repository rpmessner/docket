---
id: docket-4kb.7
title: "Question cards: a long title is cut off instead of wrapping"
type: bug
status: closed
priority: 2
parent: docket-4kb
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 229 merged: long Decisions card titles show two lines; combined gate 0; installed at 5480181."
---

## For you

A question's title is always readable in full on its card.

## Why now

You reported it on 2026-12-15 with a screenshot of a question whose title ended "…so the rest of t" at the card's edge: "the checkmarked item in the sidebar there overflows".

## Touches

The title line of question cards (open and answered), and any other card title in Decisions with the same single-line cut: steps, pull requests, work approvals. Start with a test that measures every card title against its card at 658 and in the narrowest Decisions pane.

## Leaves alone

The card's other contents and actions.

## How to check

A 120-character title wraps onto more lines inside the card at every pane width; nothing is cut at the edge and nothing overlaps the lines below.

## Risk or cost

Cards get taller with long titles.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Created without an approved epic
