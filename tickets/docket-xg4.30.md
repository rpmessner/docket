---
id: docket-xg4.30
title: "Timeline titles align; one header line; three day states"
type: feature
status: closed
priority: 2
parent: docket-xg4
blocked_by: ["docket-xg4.23"]
related: []
supersedes: []
discovered_from: docket-xg4.22
labels: ["design"]
created: 2026-12-17
closed: 2026-12-20
close_reason: "Merged as pull request 445."
stage: "end"
---

## For you
Build the approved Timeline spec (docs/specs/timeline-rows.md on spec/docket-xg4.22-timeline, approved in docket-q-4a0fbc4fdad2075f): approval moves to line two so titles align; the header is the legend only with the one-commit note in the tip on its superscript; day cells are Commit, Idle or No activity fills, with Created, Status since and Last note as one dot named in the day tip; 3:1 contrast. Mockups first: the Timeline comes to the owner as pictures.

## Why now
Spec docket-xg4.22 approved.

## Touches
Timeline rows, header, legend and day cells.

## Leaves alone
Which tickets show, their order, the date range, what counts as commit, idle or event.

## How to check
The spec's acceptance checks: equal title left edges; one-line header at 658 and 1198; a commit-plus-note day shows fill and dot with both in the tip.

## Risk or cost
Small; Timeline only.

## Visual change
Yes
