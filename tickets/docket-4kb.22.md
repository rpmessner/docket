---
id: docket-4kb.22
title: "Footer stalled count and Work approvals Stuck count disagree"
type: bug
status: closed
priority: 2
parent: docket-4kb
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-15
closed: 2026-12-16
close_reason: "Merged as pull request 250 at 8533c85; combined gate of 250, 251 and 252 exited 0; footer and Stuck both 7 in the 34-ticket test."
---

## For you

The red stalled number in the footer and the Stuck group in Decisions → Work approvals show the same number, or the footer says what the extra ones are.

## Why now

Found by the footer build (docket-4kb.15, pull request 245) on 2026-12-15: the footer counts approved design tickets that are idle, while Work approvals has listed those as quiet since pull request 236. You see "3 stalled" in the footer and fewer under Stuck.

## Touches

One definition of stalled shared by the footer chip, `docket stalled` and the Work approvals groups.

## Leaves alone

The footer layout and the Work approvals layout.

## How to check

A test with one ticket in every pickup state: the footer number equals the number of rows under Stuck. Say which definition was kept and why.

## Risk or cost

The Stop hook for coordinators reads `docket stalled`; changing its definition changes when a coordinator may stop. Tell the dotfiles and skills coordinators before it changes.

## Visual change

No

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
