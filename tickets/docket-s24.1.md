---
id: docket-s24.1
title: "Log why GitHub refused a read"
type: task
status: closed
priority: 2
parent: docket-s24
blocked_by: []
related: []
supersedes: []
discovered_from: docket-zoc
labels: []
created: 2026-12-25
closed: 2026-12-25
close_reason: "Merged in #607: GitHub refusals are logged with their reason and limits"
stage: "end"
---

## For you
The next time GitHub refuses docket a read, one log line says why: GitHub's exact message, any `retry-after`, and a `rate_limit` snapshot. No more guessing.

## Why now
On 2026-12-25 GraphQL refused with "API rate limit already exceeded" while `rate_limit` showed points left. The docket-zoc audit could not tell why: no evidence was kept.

## Touches
- The window's GitHub read error handling (`crates/docket-window/src/pulls/throttle.rs` and its callers)
- The CLI's pull request reads where they fail

## Leaves alone
- Backoff timings
- What the Pull requests screen shows (docket-jy1, docket-x44)

## How to check
A test double that refuses a read with a rate-limit answer produces the log line with message, `retry-after` and snapshot; throttle tests stay green.

## Risk or cost
The snapshot is one extra REST call per refusal, never per read.

## Visual change
No

## Details
Audit: `notes/2026-12-25-research-github-usage.md`, proposed ticket 1.

## Notes
- 2026-12-25 docket: Backlog: Created without an approved epic
- 2026-12-25 user: 2026-12-25 coordinator t805: evidence at 18:36:56 UTC. A GraphQL call (gh api graphql -i) answered HTTP 200 with errors[0].type RATE_LIMIT, code graphql_rate_limit, message 'API rate limit already exceeded for user ID 45325', headers X-Ratelimit-Resource graphql, Used 5000, Remaining 0, Reset 18:41:45 UTC. At the same moment gh api rate_limit reported graphql used 1,304-1,437 of 5,000, reset 19:05:06 UTC. Two different windows with different resets: the refused bucket is not the one rate_limit shows for this token. Log the response headers (X-Ratelimit-*) of the refused call itself, not only a rate_limit snapshot.
- 2026-12-25 user: 2026-12-25 coordinator t805, 19:32-19:35 UTC: refusals are intermittent while points remain. Same command `gh pr list --head <branch> --state all --json url` run five times in a row: refused, refused, ok, ok, ok; a `viewer` query and `docket pull show` succeeded in the same minute with X-Ratelimit-Remaining 3,717-3,756 and search 0/30 used. The refused answer is only 'GraphQL: API rate limit already exceeded for user ID 45325' (no retry-after seen). Most likely a secondary or burst limit worded like the primary one. Log the time, the command and the refused response's headers so bursts can be matched to callers.
- 2026-12-25 user: 2026-12-25 ~19:56 EST: GraphQL header said Used 5000, reset 1798245730; ten minutes earlier a call said Used 1023, reset 1798247111. The used count and the reset time both move between calls, as if separate counters answer. Install gen 93 (#604, #606) was live during this.
