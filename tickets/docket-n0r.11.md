---
id: docket-n0r.11
title: "Settings: read a pull request's line count so the size risk can be decided"
type: task
status: closed
priority: 2
parent: docket-n0r
blocked_by: ["docket-n0r.3"]
related: []
supersedes: []
discovered_from: docket-n0r.3
labels: []
created: 2026-12-25
closed: 2026-12-26
close_reason: "Merged in PR #614: a risky project with the size limit measures a PR by changed lines, excluding builds/ documents"
stage: "end"
---

## For you
A project set to wait only for risky changes, with "Pull requests over 800 lines" ticked, waits only for pull requests that really are that big.

## Why now
docket-n0r.3 can't read a pull request's size, so it counts the size as unknown, and unknown never loosens a rule: with that tick on, every pull request waits. Test: `a_risky_project_with_the_size_limit_ticked_waits_on_every_pull_request`.

## Touches
- The pull request facts docket reads from GitHub: added and removed lines
- The size risk in the merge answer

## Leaves alone
- Every other risk tick
- Unknown still counts as risky when the read fails

## How to check
On a scratch project set to risky with the size tick at 800: a 50-line pull request merges without Approve and a 900-line one waits and says why.

## Risk or cost
One more field in a read docket already makes; mind docket's GitHub use (docket-s24).

## Visual change
No
