---
id: docket-p9m.17
title: "An epic's closing pull request into main is a valid target"
type: task
status: closed
priority: 2
parent: docket-p9m
blocked_by: ["docket-p9m.11"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-20
close_reason: "Merged as pull request 454."
stage: "end"
---

## For you
When an epic branch's work is done, its closing pull request into main can be approved and merged like any other, instead of reading wrong_target.

## Why now
Merge-strategy spec: 'Closing: the closing pull request is a normal pull request: merge commit, owner Approve, carry over a clean tip merge.' docket-p9m.11 adds the warnings that tell the coordinator to open it, but kept the existing target rule, so while work_branch is configured a pull request into the default branch reads wrong_target (found by p9m.11's build).

## Touches
The merge verdict's target rule: a pull request whose head is the configured work branch and whose base is the default branch is a valid target; every other pull request into the default branch keeps today's rule (records-only aside).

## Leaves alone
The warnings (p9m.11); release branches; records merge.

## How to check
Fixture: with work_branch = B configured, a pull request B → main with owner Approve answers owner_approved; a pull request C → main still answers wrong_target; B → a release branch answers release_branch.

## Risk or cost
Medium: the merge verdict's target rule.

## Visual change
No

## Notes
