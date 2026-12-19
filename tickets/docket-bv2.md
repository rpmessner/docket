---
id: docket-bv2
title: "check-body passes design pictures the window viewer cannot reach"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-2ht.7","docket-qug"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-18
close_reason: "Merged as pull request 370."
kind: break_fix
---

## For you
`docket pull check-body` should fail when a required design picture falls outside the window's picture viewer. The window checks only the first 16 pictures in a body (images::COUNT in docket-window), but check-body reported pull request 367 complete with 20 embedded pictures, where the last 4 required captures were at positions 17-20. Coordinators use check-body before asking for approval, so the problem only showed up on your Pull requests card. Check-body should apply the same rule as the window (the same constant, not a copy) and name each capture that is out of range.

## How to check
A test body with 6 extra pictures before 14 required before/after pictures fails check-body and names the 4 out-of-range captures. The same body with the extras moved after the table passes. The body of pull request 367 at head c2c6a24e fails.

## Visual change
No

## Notes
- Owner request in issue chat for docket-2ht.7, 2026-12-18: "yes file tickets so we can update the PR so we can approve and so that this is less likely to happen in future"
- 2026-12-18 docket: Backlog: Created without an approved epic
