---
id: docket-xg4.44
title: "Stalled means a session that fell out of the normal process, not one queued for review or publish"
type: feature
status: closed
priority: 1
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-20
closed: 2026-12-21
close_reason: "Merged as pull request 502: one Stalled rule for Board, List and footer, with a Coordinator handoff shelf, per the owner pick; gate exit 0 at 0dba43e4."
stage: "end"
---

## For you
Stalled, on the Board, the List and the footer chip, only counts sessions that escaped the normal process and need someone to look, so the number means something again.

## Why now
Owner, 2026-12-20, after the window said 19 stalled when most were finished builds waiting for the coordinator to publish them (his exact words are on docket-xg4.37.2): 'I feel like stalled should be a status for sessions that have otherwise escaped the usual process and need attention of some kind, like a ! herdr agent window maybe other situations too'. Today's rule marks a claimed ticket whose build turn ended as Stalled ('turn ended · awaiting coordinator'), and docket-xg4.37.2 (PR 479) counts exactly that, so it would still say 19.

## Touches
The shared display-state rule for Stalled (Board, List, footer chip): what counts (for example a Herdr agent showing its attention mark, a usage limit, a hung gate, a claim with nothing running) and where a build that ended its turn and is queued for review or publish shows instead.

## Leaves alone
How builds, stages and holds are recorded.

## How to check
A design round pictures the new rule first: the same fixture with escaped sessions and queued-for-review builds, at 1198 dark and 658 light, on the Board, List and footer; the owner picks before anything is built. Then the chip and lanes match the picture.

## Risk or cost
Medium: it changes a state every view uses, and supersedes the counting rule in PR 479.

## Visual change
Yes

## Notes
- 2026-12-20 user: 2026-12-20 coordinator: also settle how a claimed ticket with an unreadable hold or question shows (docket-xg4.41's Board/List mismatch); its question was withdrawn as overtaken. xg4.41's pictures stay at pr-assets 4f448a5a.
- 2026-12-21 user: Owner, 2026-12-21 11:50 EST, in owner chat, with the footer reading "15 stalled": "i feel like 'stalled' should be things that aren't moving forward and have somehow escaped the entire docket process; like docket is unable to move osmething forward and also it's not in ome of the registered states; like 'stalled' should be something I need to remedy somehow, not just a normal part of the flow where something is waiting for a slot or soemthing". Owner-chat reading, for the design round: three tests, all required. (1) It is not moving. (2) It is in none of docket's registered states (waiting for a slot, held, in review, waiting on him, needs design, building and the like are all registered, so none of them is Stalled). (3) He has to do something to fix it. Waiting for a slot is named by him as not Stalled.
- 2026-12-21 user: 2026-12-21 coordinator t5cg: interpretation given to the build (mine, from the owner principle): a claimed ticket with no build that is waiting in the slot line or holds a live grant is a normal wait, not Stalled; it is Stalled only when it is out of the line with no live grant (for example stopped after a start that went away, docket-nwi.37). The fixture ticket Harbor-02 becomes such a stopped job so the pictured four hold.
