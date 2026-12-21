---
id: docket-j7g
title: "Window test: approval notice delivered after the coordinator comes back"
type: task
status: closed
priority: 3
parent: null
blocked_by: []
related: ["docket-8cn","docket-8pu"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-19
close_reason: "Merged as pull request 387."
stage: "end"
---

## For you
A window-level test proves an approval notice is delivered after the coordinator becomes reachable again. Today the retry is covered only below the window.

## Why now
Left open by docket-8cn, and carried again in docket-8pu's report.

## Touches
Window input tests with a fake `hc`.

## Leaves alone
Product code, unless the test finds a bug.

## How to check
In the test, an approval made while the fake coordinator is unreachable is delivered once the fake becomes reachable, and the journal has a notice_sent line for it.

## Risk or cost
Small: test only.

## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
