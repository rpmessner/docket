---
id: docket-p9m.10
title: "Merge order from ticket dependencies"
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
closed: 2026-12-19
close_reason: "Merged as pull request 422."
stage: "end"
---

## For you
A pull request can't merge while its ticket waits on another open ticket, in this repo or another, so merge order needs no hand-made holds.

## Why now
Merge-strategy spec (docs/specs/merge-strategy.md, design pack beside it), accepted in docket-q-07c4dc907d74a354; breakdown approved in docket-q-d8480292c2152481.

## Touches
docket's merge verdict: reason blocked with blockers, reading dependencies the way docket ready does, foreign repos included.

## Leaves alone
Approve itself; records-only pull requests (exempt); the window.

## How to check
A pull request whose ticket waits on an open ticket in another repo returns approved false, reason blocked, blockers naming it, even with Approve; closing the blocker turns it into owner_approved with no other action. An unreadable foreign blocker returns unavailable.

## Risk or cost
Medium: a wrong blocker read stops merges; fail closed.

## Visual change
No

## Details
Spec decisions 13 (blocked), 14 step 6, 15 and 16; acceptance check Order. The ticket comes from the head branch name (<kind>/<prefix>-<id>-<slug>); no ticket named, no check. Owner Approve does not override an open blocker. Test seam: Store::merge_verdict tests and the foreign-blocker fixtures; CLI with fake gh.

## Notes
- 2026-12-19 user: Coordinator: small addition. #420 didn't update 'docket pull show --help', which still documents only owner_approved (and records_only?). While you add 'blocked', make the help list every reason pull show can answer: owner_approved, approval_carried (with approved_head), records_only, blocked (with blockers), and the refusals. Keep it to the help text and any skill.txt line.
