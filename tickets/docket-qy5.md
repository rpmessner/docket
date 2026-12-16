---
id: docket-qy5
title: "Your steps: the empty square on an open step looks like a missing icon"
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
close_reason: "Pull request 217 merged: a real checkbox on every open step, same path as Done; keyboard reachable in both layouts. Gate 0 on the merged tip."
---

## For you
An open step in Your steps no longer starts with an empty square that looks like an icon failed to load.

## Why now
You reported "seem to be missing icons" on 2026-12-15 and then identified it as the square in front of the "Move docket-fn8 to Backlog" step. The square is deliberate: an unticked box for a step not yet done (a done step gets a tick). It reads as a missing picture, and it looks clickable but does nothing; Done is a separate button.

## Touches
- The mark in front of an open step, and of each action inside a step with several actions
- The matching mark on finished steps under "Show done", so open and done read as a pair

## Leaves alone
- Add result, Cannot do and Done
- Step text, links, order and counts

## How to check
At 658 and 1198 an open step's mark reads as "waiting on you" in the needs-you colour and cannot be mistaken for a broken image or a checkbox; a done step's mark reads as finished.

## Risk or cost
Small.

## Visual change
Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
