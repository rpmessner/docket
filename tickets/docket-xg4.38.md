---
id: docket-xg4.38
title: "A design with more than 8 changes can't publish: 16-picture limit vs one before/after pair per change"
type: bug
status: closed
priority: 1
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-19
closed: 2026-12-21
close_reason: "PR #492 approved and merged at 5aaa2fe6; installed (receipt generation 64 at 87e8c8a9); gate passed"
stage: "end"
---

## For you
A pull request for an approved design with many changes can be published and reviewed with every picture: you see each approved change before and after, however many there are.

## Why now
docket-xg4.35 (Fitted cards) has 10 approved changes. Close-out (skills dispatch) requires a before and after image for every approved change, which is 20 pictures, but docket's pull body check refuses more than 16 (evidence::PICTURE_LIMIT, which is also how many the window's Pull requests screen shows). So xg4.35 can't publish. The design question itself fit only because it showed before once per change.

## Touches
docket-core evidence::PICTURE_LIMIT and design_review's body check, and the window's pull request picture viewer (pulls/images.rs). Coordinate with skills' closeout.py, which demands coverage of every change.

## Leaves alone
The rule that every approved change is shown before and after.

## How to check
A body with 10 changes and 20 distinct pictures passes check-body, and the window shows all 20, paging if needed. A test pins it.

## Risk or cost
Small. The viewer needs to page beyond 16.

## Visual change
Yes

## Notes
