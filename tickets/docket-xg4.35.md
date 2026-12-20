---
id: docket-xg4.35
title: "Pull request card leaves an empty band under its action row"
type: bug
status: open
priority: 2
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-19
closed: null
close_reason: null
stage: "build"
---

## For you
A pull request card ends just below its last line, without a tall empty band.

## Why now
Seen in docket-xg4.25's design round: on today's per-repo card, #17's 'Send back is available only for blockers' note has about 45 px of empty card below it (same on the All projects mockups).

## Touches
The shared pull request card's bottom padding and min height.

## Leaves alone
The card's content, actions and order.

## How to check
Captures at 1198 and 658: the gap below the last line matches the card's top padding on every card state (waiting, sent back, with and without a note).

## Risk or cost
Small, visual.

## Visual change
Yes

## Notes
