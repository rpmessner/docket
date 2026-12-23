---
id: docket-xg4.37.2
title: "Footer: what the stalled chip counts"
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
closed: 2026-12-21
close_reason: "Superseded: pull requests 502 and 496 already do what pull request 479 did. 479 closed unmerged with the owner accepting the drop (docket-q-f6807d7bcbbc554e); its three extra test checks are kept as docket-xg4.47."
stage: "end"
---

## For you
The footer chip counts what you picked: tickets whose build stalled, or every approved ticket nobody is working on.

## Why now
Split from docket-xg4.37's design round, which found two independent choices; docket allows one open design question per ticket, so each has its own.

## Touches
The footer chip and its label.

## Leaves alone
The other status words (docket-xg4.37) and xg4.24's marks.

## How to check
The owner picks from the pictures; the build matches the picked picture at 1198 dark and 658 light.

## Risk or cost
Small; presentation only.

## Visual change
Yes

## Notes
- 2026-12-20 user: Owner, 2026-12-20, after asking why the window said 19 stalled (most were builds that had finished and were waiting for the coordinator to publish them one at a time, not stuck): "I feel like stalled should be a status for sessions that have otherwise escaped the usual process and need attention of some kind, like a ! herdr agent window maybe other situations too". Instruction for the coordinator: take this as his direction for what the chip counts. Stalled means a session that fell out of the normal process and needs someone to look, for example a Herdr agent terminal showing the attention mark, a usage limit, a hung gate, a claimed ticket with nothing running. A build that ended its turn and is queued for review or publish is inside the normal process and should not count. Show him this in pictures before building, whatever the earlier design round chose.
- 2026-12-20 user: 2026-12-20 coordinator: compared with the owner's Stalled direction. What was built (PR 479) counts what the Board calls Stalled, which includes a claimed ticket whose build turn ended ('turn ended · awaiting coordinator'), exactly the queued-for-publish case he says shouldn't count. So it differs. Not merging 479 as is; the new meaning is docket-xg4.44, which starts with a design round in pictures. 479's chip look (pause bars, '1 stalled') can stay once xg4.44 decides what it counts.
