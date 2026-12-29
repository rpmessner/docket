---
id: docket-nwi.44
title: "Holds can wait until a date"
type: feature
status: closed
priority: 3
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-22
close_reason: "Merged in #528: a hold can wait until a date without going stale"
stage: "end"
---

## For you
A ticket that is waiting for a date (a measurement week, a scheduled check) can be held until that date without being reported as stalled every hour.

## Why now
2026-12-21: docket-p9m.19.4 (the score-only collision week) is merged and waits until 2026-12-27 21:27 UTC before its report. A plain hold goes stale after 60 minutes, and no other hold kind means "until a date". The coordinator had to use `condition:harness --reset-at`, which mislabels it.

## Touches
`docket hold --waits-on`: a date kind (for example `until:<UTC RFC 3339>`) that is not stale before that time and reports clearable after it. go-state and the stalled check treat it like other timed holds.

## Leaves alone
Other hold kinds; approval; slots.

## How to check
- Hold a Go ticket until a future time: it is not listed as stale or stalled before then, and is listed as clearable after.
- Re-hold docket-p9m.19.4 with the new kind.

## Risk or cost
Small.

## Visual change
No
