---
id: docket-xg4.35
title: "Pull request card leaves an empty band under its action row"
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
closed: 2026-12-23
close_reason: "merged #541 as d7f11a789ad11e75d927dda306772fcc90f901c0"
stage: "end"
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
- 2026-12-22 user: [instruction 6ae3a79e278d] Owner (2026-12-22, owner-chat) asked what happened to this ticket; the window shows it Stalled, "No coordinator handoff recorded". Pickup is turn_ended: the build finished its turn about 18 hours ago and no coordinator step followed (it was not one of the builds stopped or resumed for the 2026-12-21 pause, so the pause gives no reason to leave it). Terminal t3ky is live, pi done, stage correct. Last record: gate pass at 2026-12-22T00:00Z on 10d59bd5 (builds/docket-xg4.35/gates.json). Review the round and move it on to publish or the owner's design check.
- 2026-12-22 user: [instruction 6ae3a79e278d acting] coordinator t5cg reviewing the round at 10d59bd5
- 2026-12-22 user: [instruction 6ae3a79e278d done] report-r6 at c1c61210 reviewed and accepted; queued for publish
