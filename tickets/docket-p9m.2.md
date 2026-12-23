---
id: docket-p9m.2
title: "When do epic or integration branches merge to main, and who notices?"
type: decision
status: closed
priority: 2
parent: docket-p9m
blocked_by: ["docket-p9m.1"]
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:grilling"]
created: 2026-12-19
closed: 2026-12-19
close_reason: "Epic branches record epic and end condition; docket check warns at epic close or 3 days behind main; coordinator opens the main PR the same day; release branches are declared and left to the owner."
---

## For you
Decide the lifetime of a non-main work branch.

## Why now
Part of the merge-strategy map (docket-p9m); you picked the full strategy for all repos (docket-q-9d8edb3df0eb1c8c).

## Touches
A decision recorded on this ticket; no code.

## Leaves alone
Everything outside this question.

## How to check
The resolution note answers the Question.

## Risk or cost
None until the spec.

## Visual change
No

## Details
### Question
When a non-main work branch exists, what triggers its merge into main (epic close, a time limit, every green tip, by hand), who opens that pull request, and what warns when a branch outlives its reason, as the Split desk branch did?

## Notes
- 2026-12-19 user: Owner, 2026-12-19 (docket-q-a9269db7905f008e): yes. An epic work branch records its epic and end condition in docket.toml. When the epic closes or the condition is met, docket check warns and the coordinator opens the pull request into main the same day. docket check also warns when any work branch is 3 days behind main. Release branches (such as staging to production) are a separate kind: declared per repo, outside docket's merges, promoted by hand.
