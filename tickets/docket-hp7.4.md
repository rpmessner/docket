---
id: docket-hp7.4
title: "Smaller savings: checkout path from pull show, guard paths from docket"
type: chore
status: closed
priority: 3
parent: docket-hp7
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 226 merged; guard paths and pull checkout answer on the real repository after install; pull show still five keys."
---

## For you

A few fewer process starts on every merge and every shell command an agent runs.

## Why now

On 2026-12-15 you asked: "let's critique our integrations with our various python scripts and see if things can be brought inside the app if appropriate and it would make things faster". A read-only review measured the scripts and found record logic copied out of docket into Python, some of it already disagreeing with docket. merge-approval.py runs `git remote get-url` for every configured repository to find a checkout; three guards hard-code docket's record folders and owner verbs.

## Touches

`docket pull show --json` also returns the checkout path; a `docket guard paths --json` (or a shared test) so a renamed folder is caught.

## Leaves alone

What the guards allow.

## How to check

The merge guard needs one docket call; a renamed store folder fails a test.

## Risk or cost

Small; the guard is safety code, so its tests run against the real binary.

## Visual change

No

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
