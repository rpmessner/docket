---
id: docket-p9m.14
title: "Formal check: carried approval only over clean tip merges"
type: task
status: closed
priority: 2
parent: docket-p9m
blocked_by: ["docket-p9m.8"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-20
close_reason: "Merged as pull request 453."
stage: "end"
---

## For you
A model-checked guarantee that a carried approval can't cover anything but clean merges of the base into what you approved.

## Why now
Merge-strategy spec (docs/specs/merge-strategy.md, design pack beside it), accepted in docket-q-07c4dc907d74a354; breakdown approved in docket-q-d8480292c2152481.

## Touches
A repo-local verify skill for the carry rule.

## Leaves alone
Product behaviour.

## How to check
The verify skill checks that a head reads approval_carried only if its tree equals the clean merge of an owner-approved head with base commits, at every step of its chain, and fails on a seeded bug.

## Risk or cost
Low.

## Visual change
No

## Details
Design pack Formal check line. The owner's Go starts create-formal-verification-skill on the built code.

## Notes
