---
id: docket-aub.2
title: "What counts as building, on deck and blocked, and what does each reason say?"
type: decision
status: closed
priority: 2
parent: docket-aub
blocked_by: ["docket-aub.1"]
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:grilling"]
created: 2026-12-26
closed: 2026-12-26
close_reason: "Answered: owner said yes to all (docket-q-ba5d387fc89e62c5); groups and reasons in the notes and docs/specs/home.md"
---

## For you
Every open ticket has one clear place on the home page, with a plain reason when it isn't moving.

## Why now
Round 1 set the three groups. The edge cases decide whether the page can be trusted.

## Touches
Planning only.

## Leaves alone
Code.

## How to check
A resolution note gives the rule for each group and the wording of each reason, and says what happens to docket-aig.

## Risk or cost
Planning cost only.

## Visual change
No

## Details
### Question
Where does each of these go: a build waiting for review, publishing or a re-test; a pull request waiting for the owner; an approved pull request not merged yet; a ticket waiting for a slot; a hold until a date or for a machine; a build that stopped; approved work behind another ticket; unapproved work? Which blocked groups are there, in what order, and what does "stalled" mean after this? How far down does on deck go?

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
- 2026-12-26 user: Owner answered "yes to all" (docket-q-ba5d387fc89e62c5, 2026-12-26). Groups, top to bottom: Stuck (hidden when empty: failed builds, usage limits, finished work nobody picked up for 30 minutes, approved pull requests not merged after 2 hours), Building (code being written now), Finishing up (review, testing, publishing, approved and waiting to merge, with how long ago it was approved), On deck (granted then the machine line, in start order with places; when empty it says why and links to Work approvals), Blocked (one row per cause with the number held up, opening to the tickets; order: waiting for you, other tickets with the most held up first, dates and machines). A pull request waiting for Approve is under Waiting for you. Stuck becomes the only meaning of stalled in docket, which settles docket-aig. New facts wanted: time in stage, fix round, and when a test pass is running (needs a small skills change).
