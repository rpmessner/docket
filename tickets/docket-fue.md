---
id: docket-fue
title: "Checking GitHub costs nothing when nothing has changed"
type: feature
status: deferred
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-31
closed: null
close_reason: null
---

## For you
Docket and foreman keep working however often they check GitHub, because checking for changes when nothing has changed costs nothing.

## Why now
Owner, 2026-12-31: "are we working on making the gh api use less ridiculous/". GitHub's GraphQL limit ran out again that morning, after docket's worst polling was removed.

## Touches
- The window's pull request refresh, which lists each project's open pulls about once a minute while you are looking at them.
- The single pull request reads behind Approve and a build's merge request.
- Foreman's reads of its own pull requests. Split that into a foreman ticket when this starts.

## Leaves alone
- What the Pull requests screen shows, and the approval rules.

## How to check
- Leave the window open for ten minutes with no pull requests changing. Neither GitHub limit moves by more than a few calls.
- Use up the GraphQL limit. The Pull requests screen, Approve and a build's merge request still work.
- Push to a pull request. The window shows it at the next refresh.

## Risk or cost
Medium. The checks, files and merge state come from separate REST calls, so the reader has to put them together and keep saved copies.

## Visual change
No

## Details
Today these reads use `gh pr list` and `gh pr view`, which are GraphQL. REST has its own 5,000 an hour, and it was at 0 used while GraphQL was refused.

Measured 2026-12-31 on `GET /repos/OWNER/REPO/pulls?state=open`: three repeats sent with `If-None-Match` each returned 304, and `X-RateLimit-Used` stayed at 4.

The account has two GraphQL windows at once and a reading can come from either, so check both before saying usage is low. See `notes/2026-12-26-research-github-graphql-second-allowance.md`.
