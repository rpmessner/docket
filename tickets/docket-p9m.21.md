---
id: docket-p9m.21
title: "Prototyping builds that skip review: gate evidence and a pre-PR review-routing read"
type: feature
status: closed
priority: 2
parent: docket-p9m
blocked_by: ["docket-p9m.16"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-21
close_reason: "PR #473 approved and merged at b6c30477; installed (receipt generation 64 at 87e8c8a9); gate passed"
stage: "end"
---

## For you
A prototyping project's build can skip review and still merge as type_prototyping on its gate alone, and dispatch can ask docket before opening a pull request whether a project's builds go through review.

## Why now
From skills sk-zss.2's build (the owner's merge-types spec, sk-zss), 2026-12-20. skills blocks sk-zss.4 (prototyping builds skip review) on this ticket.

## Touches
1. Gate evidence: Stages::load accepts gate evidence only on build→review and review evidence only on review→publish, so a build that goes build→publish records no gate evidence and never reads type_prototyping. docket-p9m.16 (building now) reads head-bound check entries, including the gate check that publish writes at the pushed head. Check first whether that closes this gap. If it does, add a test for the skip-review path. If not, accept gate evidence on the move a prototyping build actually takes.
2. A read-only CLI lookup, usable before a pull request exists, of a project's review routing: its type from owner settings plus the shared default-branch rules, answering whether builds go through review.

## Leaves alone
Production verdicts, guards, docket pull show JSON v1 and who may write owner settings.

## How to check
A prototyping fixture going build→publish with a passing gate check at the pushed head reads type_prototyping. The same fixture with a failing gate, or one in a personal project, doesn't. The routing lookup returns the type and review routing for personal, prototyping, production and unknown projects, needs no pull request, and matches what the verdict later applies.

## Risk or cost
Medium: next to the merge verdict.

## Visual change
No
