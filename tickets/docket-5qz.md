---
id: docket-5qz
title: "Should tickets live on their own branch that docket syncs by itself?"
type: decision
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-n0r.9"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-25
closed: 2026-12-25
close_reason: "Merged in #605: tickets-branch recommendation and trial"
stage: "end"
---

## For you
A written recommendation, with a small trial, on whether tickets should move to their own branch that docket commits to and syncs. You decide; nothing moves in this ticket.

## Why now
Ticket edits wait uncommitted until a pull request carries them: one in skills had waited 108 hours. About a third of docket commits in 30 days (759 of 2,273) touched only tickets or build records.

## Touches
- A design document with the options, what each breaks and how to go back
- A trial in a scratch repository

## Leaves alone
- Every real repository and its tickets
- Owner decisions, which already live outside the tracked files

## How to check
Read the recommendation, then try the scratch repository: edit a ticket in one checkout and see it arrive in another without a pull request.

## Risk or cost
Tickets would no longer sit beside the code in a normal checkout or show up in a pull request. Agents, guards and work trees read them there today.

## Visual change
No

## Details
Questions to answer:
- What happens when two machines or work trees edit the same ticket?
- How do agents and search still read tickets as plain files?
- Do specs, briefs and reports move too, or stay with the code?
- Can project settings (docket-n0r.9) use the same saving and syncing?
- Does it replace records pull requests and the records_merge setting?
- Is keeping the current layout better? Compare it fairly.

Agreed in docket-q-491c792d846b3215. Measured in the docket checkout on 2026-12-25.

## Notes
- 2026-12-25 docket: Backlog: Deferred by request
