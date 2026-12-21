---
id: docket-1ph.3
title: "Phone inbox: share the window's owner actions"
type: task
status: closed
priority: 2
parent: docket-1ph
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 465."
stage: "end"
---

## For you
The window's answer, step-outcome and Approve actions move to one shared place, so the phone can't take a weaker path than the window.

## Why now
Phone inbox spec, decision 1: share the approval operation, not just its final disk write.

## Touches
Where answering a question, marking a step done or cannot-do, and Approve live; the window calls the shared version.

## Leaves alone
Window behavior, policy, delivery, receipt formats and the merge verdict.

## How to check
Every existing window, question, step and pull receipt test passes unchanged; the window's Approve still runs its live checks through the shared path.

## Risk or cost
Medium: a refactor next to Approve.

## Visual change
No

## Details
Interfaces: produces shared owner operations (answer a question at a revision, record a step outcome on a snapshot, Approve a pull at a pinned head) for tickets 4 and 5.
