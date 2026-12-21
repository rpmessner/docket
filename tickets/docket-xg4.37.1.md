---
id: docket-xg4.37.1
title: "Board: where a ticket waiting for a build slot sits"
type: task
status: closed
priority: 2
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 481."
stage: "end"
---

## For you
A ticket with Go that's waiting for a build slot shows where you picked: in Ready with a slot mark, or in its own Slot wait lane, instead of next to tickets held for you in Blocked.

## Why now
Split from docket-xg4.37's design round, which found two independent choices; docket allows one open design question per ticket, so each has its own.

## Touches
The Board's lane for slot-waiting tickets (pickup_rows).

## Leaves alone
The other status words (docket-xg4.37) and xg4.24's marks.

## How to check
The owner picks from the pictures; the build matches the picked picture at 1198 dark and 658 light.

## Risk or cost
Small; presentation only.

## Visual change
Yes

## Notes
