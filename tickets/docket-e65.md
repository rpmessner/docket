---
id: docket-e65
title: "Approved work isn't picked up after a model limit, a cleared hold or a sent-back pull request"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-18
close_reason: "Merged as pull request 363 (docket half; skills half is sk-z5v, sk-vat, sk-flt)."
---

## For you
Approved work keeps moving without you asking. Today, on another machine's project, it stalled on 2026-12-17 and 18 in four ways, and each time the owner had to step in:
- builds that hit a model's usage limit were not marked stalled, and new builds kept picking the exhausted model;
- holds set for an expired sign-in stayed after the sign-in was restored, shown to the owner as waiting on you although the coordinator had set them and could clear them;
- two pull requests sent back from the window got no new commits or build for over an hour, and one ticket still showed in review;
- after a harness question was answered, nothing started until the owner asked.
The common cause: the coordinator only acts when a message wakes it, and nothing wakes it when a hold's cause clears, a send-back arrives or a build fails on a usage limit.
## Why now
Go means build. Each of these needed the owner to notice and step in.
## Touches
Docket's part: (1) a hold the coordinator set for a machine condition (sign-in, quota, harness) is its own typed kind with a recheck, shown as the coordinator's, not waiting on you; (2) a send-back delivery wakes the coordinator and moves the ticket out of in review; (3) docket stalled reports a build that stopped on a usage limit as stalled with that cause. The skills part (default model, per-repo fallback list, a harness question holding only the launches it affects, rechecking on a timer) goes to the skills repo.
## Leaves alone
Owner holds and questions; the approval and merge rules.
## How to check
In a scratch repo: a coordinator hold with a machine-condition kind shows as the coordinator's in docket ready --go and clears when its recheck passes; sending back a pull request delivers a wake line to the coordinator and the ticket leaves in review; a build terminal that ended on a usage-limit error shows in docket stalled with that cause.
## Risk or cost
Medium: touches holds, delivery and stalled, which the stop hooks and go-state read.
## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
