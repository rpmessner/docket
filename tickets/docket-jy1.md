---
id: docket-jy1
title: "Pull requests: say \"rate limit\" instead of \"GitHub unavailable\" and back off until reset"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 316."
---

## For you
When GitHub refuses requests because the account's hourly GraphQL allowance (5,000 points) is used up, the Pull requests screen says "GitHub unavailable or offline", which reads like an outage or a network fault. Seen 2026-12-17: `gh` returned "GraphQL: API rate limit already exceeded" around 16:20 UTC; at 17:06 UTC 1,487 points had been used in the 40 minutes since the 16:27 reset. All Docket windows (desktop, my_mac, work_mac) and every coordinator share one GitHub account, and each window refreshes pull requests every 60 seconds per repo. Docket should say what happened and back off: name the rate limit and the reset time, stop polling until then, and resume on its own. As part of the fix, measure how many points one window spends per hour per repo so the polling cost is known.

## How to check
With `gh` stubbed to fail with the rate-limit message, the Pull requests screen shows a rate-limit notice with the reset time instead of "GitHub unavailable or offline", sends no further requests before the reset, and refreshes by itself afterwards. A real offline failure still shows the offline message. A short measured figure for points per hour per open window is in the report.

## Visual change
Specified
> GitHub rate limit reached. Pull requests refresh again at HH:MM.
