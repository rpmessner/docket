---
id: docket-8o4
title: "Unparking does not wake the coordinator, and a build stuck on the gate shows as building"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-18
close_reason: "Merged as pull request 357."
---

## For you
You parked and then unparked docket expecting the stuck work to start moving. Nothing changed, because park and unpark only switch new launches and notices on and off. They never wake the coordinator or look at running builds. The stall on 2026-12-18 was a docket-window test from docket-a56's worktree spinning for 11 hours while holding the shared gate lock. Four builds queued behind it, and nothing raised it until you asked. Unparking should at least wake the coordinator to check for stalls (docket stalled, live builds, gate locks), and the check should surface a build that has waited on the gate for hours as stalled. Today it shows as "building".

## How to check
Reproduce first: with a build waiting on a held gate lock, park and unpark from the window. Today the coordinator stays idle and docket stalled lists the build as building. After the fix, unparking wakes the coordinator, and a build waiting on the gate longer than a set limit shows as needing attention.

## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
