---
id: docket-2ht.5
title: "Paired skills and dotfiles components travel with each docket revision"
type: feature
status: closed
priority: 2
parent: docket-2ht
blocked_by: ["docket-2ht.2"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 327."
---

## For you
Each docket revision declares the tested skills and dotfiles commits, components and required capabilities per role. The updater stages only declared components from trusted sources, checks the actual launcher, prompt paths and skill lookup, and keeps the old set until all pass. work_mac: use an equivalent owner-reviewed merged fork revision or report "Waiting for fork"; never write to forks. Dotfiles limited to docket tasks and prerequisite checks; incompatible live guards report "Waiting for hook update".

## Why now
Part of docket-2ht (owner Go 2026-12-17 via docket-q-6ac977c77ae0d7dc). Spec: docs/specs/bootstrap.md, decisions 5-7, merged in pull requests 303 and 317.

## Touches
A declaration file in docket and the updater's component staging; the skills and dotfiles coordinators supply their parts.

## Leaves alone
The update indicator's look (docket-iim, Pill picked); other parts of the epic.

## How to check
A revision declaring a newer skills commit stages it with docket and switches together; an unrelated upstream merge triggers nothing; a missing fork port waits and rechecks.

## Risk or cost
Runs new code automatically on other machines; keep every step reversible and verified.

## Visual change
No
