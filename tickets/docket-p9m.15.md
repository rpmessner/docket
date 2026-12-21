---
id: docket-p9m.15
title: "Check a carried approval's base commits against GitHub"
type: task
status: closed
priority: 2
parent: docket-p9m
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-20
close_reason: "Merged as pull request 429."
stage: "end"
---

## For you
A carried approval can't be faked by pointing docket's cached copy of main at a commit GitHub's main doesn't have.

## Why now
docket-p9m.8 carries approval when the second parent is on the cached origin/<base> first-parent line. Anything that can write local refs could move that cache and get approval_carried for content you never saw. Records merge has the same trust in cached refs.

## Touches
The carry check in docket's merge verdict: confirm, through the pull request's GitHub data the verdict already reads, that each carried second parent is on GitHub's base branch.

## Leaves alone
The carry rule itself; records merge's trust (a separate question).

## How to check
A tip merge of a commit that is on the cached base but not on GitHub's base reads stale; a real tip merge still reads approval_carried.

## Risk or cost
One more GitHub read per carried verdict; fail closed when it can't be read.

## Visual change
No

## Notes
