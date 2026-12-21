---
id: docket-xg4.28
title: "Board sections in urgency order, Finished compact"
type: feature
status: closed
priority: 2
parent: docket-xg4
blocked_by: ["docket-xg4.23"]
related: []
supersedes: []
discovered_from: docket-xg4.20
labels: ["design"]
created: 2026-12-17
closed: 2026-12-20
close_reason: "Merged as pull request 446."
stage: "end"
---

## For you
Build the approved Board sections spec (docs/specs/board-sections.md on spec/docket-xg4.20-board-sections, approved in docket-q-accd101dc515f81f): sections run Active, Cross-blocked, Idle, Outside epics, Finished; Finished shows 3 most recent with 'Show all N' (kept per repo while the window is open); Finished rows are one line; the Finished filter still shows all. Mockups first: the compact Finished section comes to the owner as pictures.

## Why now
Spec docket-xg4.20 approved.

## Touches
The Board epic overview section order, Finished rows and its expand control.

## Leaves alone
Epic grouping rules, filter chips, other sections' tiles, the Board inside an epic.

## How to check
The spec's acceptance checks: Outside epics with building tickets in view before Finished; 3 rows and 'Show all 8'; filter shows all; one-line rows.

## Risk or cost
Small; Board only.

## Visual change
Yes
