---
id: docket-p9m.19.7
title: "Collisions: join each launch to its pull request's publication and head moves"
type: task
status: closed
priority: 3
parent: docket-p9m.19
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 487."
stage: "end"
---

## For you
The collision report can check predicted waits against real trial merges, because each build is tied to the pull request it published and the heads it moved through.

## Why now
docket-p9m.19.4's dry run had three sampled pairs and none could be checked: their later pull request pins weren't recorded, since the capacity roster isn't always read (builds/docket-p9m.19.4/report.md).

## Touches
A record joining a verified ticket launch to its pull request publication and later head and target moves: canonical PR, head and base SHAs, timestamps, and whether the objects are available locally.

## Leaves alone
Grants, rank and merge policy.

## How to check
A fixture launch that publishes and then moves its head yields a joined record the report uses to run a trial merge; a launch that never publishes is reported as such, not as a miss.

## Risk or cost
Small to medium.

## Visual change
No
