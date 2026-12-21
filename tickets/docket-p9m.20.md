---
id: docket-p9m.20
title: "Verdict explains what a personal or prototyping pull request still needs"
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
closed: 2026-12-20
close_reason: "Merged as pull request 475."
stage: "end"
---

## For you
The Pull requests screen can say exactly what a personal or prototyping pull request is still missing before it goes in without your Approve, from the same check that decides the merge.

## Why now
docket-sux's picked design (Inline requirements, docket-q-6b5085900809418f) shows each missing item as a chip. The verdict today merges missing gate, missing review and protected-path refusals into one Missing or Stale answer, so the window can't tell them apart.

## Touches
A read-only explanation from the existing verdict evaluator, for one pull URL at its exact head:
- the project type, with unknown or unreadable kept distinct from Production;
- which typed-route requirements are outstanding: gate evidence at this head, and a clean review (Personal only, including a review the verdict carries to this head), with unmet evidence kept distinct from an unreadable check;
- a positively identified protected-path or one-way refusal, kept distinct from unavailable policy or metadata;
- whether this head is already allowed by the typed route or another accepted route, or whether typed policy doesn't apply or wasn't evaluated.

## Leaves alone
Merge policy, the verdict itself, docket pull show --json v1, approvals and guards. There's no second policy evaluator.

## How to check
Unit tests on the explanation: Personal with gate and review missing, with only review missing, and with neither; Prototyping with gate missing; a protected-path change; an unreadable check; production; a head that moved since the evidence was recorded. Each explanation agrees with the verdict for the same inputs.

## Risk or cost
Medium: it sits next to the merge verdict and must not change it. docket-p9m.16 (check entries) is changing the same reader now.

## Visual change
No

## Notes
- 2026-12-20 coordinator: from docket-sux's design round report (builds/docket-sux/report.md, Dependency section).
