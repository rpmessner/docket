---
id: docket-c9s.8
title: "Public mockups: flag the owner's real name in design pictures before publishing"
type: chore
status: closed
priority: 2
parent: docket-c9s
blocked_by: []
related: []
supersedes: []
discovered_from: docket-c9s.7
labels: ["lesson"]
created: 2026-12-22
closed: 2026-12-22
close_reason: "Moved to the skills repo: the check belongs in dispatch's design-round publish path (file-design-question.py or a pr-assets helper), not in docket. Handed to the skills coordinator t5c8 on 2026-12-22."
---

## For you
A design round's pictures can't go public with your real name in them. Before the pictures are published, a check reads their fixture text and refuses one that uses the configured owner's name.

## Why now
2026-12-22: docket-c9s.7's Origin mockups said 'Raised by Ryan'. The coordinator caught it by eye before publishing to the public pr-assets branch, and the build re-rendered with 'Sam'. Nothing enforced it.

## Touches
The design-round picture path: a prototype fixture check that the builder runs, and the coordinator's pr-assets publish step.

## Leaves alone
The pictures' content otherwise; private local-mode evidence.

## How to check
check: refusal in the design-round publish step
blocks: fixture text 'Raised by Ryan in owner chat' (the configured owner name)
passes: 'Raised by Sam in owner chat'
State: filed.

## Risk or cost
Low. A name list from local config only; never committed.

## Visual change
No
