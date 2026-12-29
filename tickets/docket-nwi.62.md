---
id: docket-nwi.62
title: "Go pickup: a failed pull request read must not read as unclaimed"
type: bug
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-25
closed: 2026-12-25
close_reason: "Merged in #601: a failed pull request read is unknown, not unclaimed"
stage: "end"
---

## For you
When docket cannot read GitHub (for example the account hit its hourly request limit), a ticket whose pull request is open no longer shows as "unclaimed" in the Go queue, and the coordinator gets no "[dispatch] recheck: unclaimed" for it. The pickup says the pull request state is unknown instead.

## How to check
With GitHub reads failing (GraphQL refused), a Go ticket at stage merge-approval with an open pull request reads `pickup` in_review or an explicit unknown in `docket ready --go --json`, never `unclaimed`, and no recheck wake names it. With reads working, nothing changes.

## Visual change
No

## Details
Seen 2026-12-25 from 08:30 to 10:35 UTC: docket-ism (stage merge-approval, PR #600 open at 5218f7f9, confirmed through the REST API) read `unclaimed` while GraphQL answered "API rate limit already exceeded". The coordinator got repeated recheck wakes for it. Related: docket-jy1 and docket-x44 (the Pull requests screen side of rate limits).
