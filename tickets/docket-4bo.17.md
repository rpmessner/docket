---
id: docket-4bo.17
title: "Far pull outcomes: merged and closed wakes"
type: task
status: closed
priority: 2
parent: docket-4bo
blocked_by: ["docket-4bo.16"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: 2026-12-16
close_reason: "Merged as pull request 285 at d04e9625; 24 remote tests with a fake far machine (merged and closed wakes once, reconnect baselines, uncertain sends not retried); installed here. Not tried on work_mac: no real project using docket there yet."
---

## For you
When a pull request on another machine's project is merged or closed, that machine's coordinator is woken once, as it is for ready work, and the alert here names the machine.

## Why now
R13b covers ready, merged and closed. docket-4bo.16 builds ready and its delivery guards; the far snapshot lists only open pull requests, so merged and closed need their own slice.

## Touches
The far snapshot gains recent pull outcomes; the open window tracks them per machine with startup baselines; docket remote notify sends op merged or closed with the pull URL, rechecking the GitHub outcome and far route first; same duplicate suppression and no retry of uncertain delivery as ready.

## Leaves alone
Ready wakes (docket-4bo.16), far merges (never), and how the local pull list looks.

## How to check
Tests with a fake far machine: a pull merged there wakes its coordinator once with the URL; a reconnect does not re-send; a closed pull sends closed; an uncertain send is not retried. Then one trial with work_mac.

## Risk or cost
A wrong baseline after reconnect would re-wake for old merges; tests pin reconnect.

## Visual change
No

## Details
docs/specs/remote.md R13b. Split from docket-4bo.16 at the build's question, 2026-12-17.
