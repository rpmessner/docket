---
id: docket-n0r.3
title: "Merges follow the project’s approval setting"
type: feature
status: closed
priority: 2
parent: docket-n0r
blocked_by: ["docket-n0r.2","sk-04s.1","sk-04s.2"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-25
closed: 2026-12-25
close_reason: "Merged in #613: merges follow the project's approval setting"
stage: "end"
---

## For you
A project can always wait for your Approve, wait only for risky changes, or never wait except for one-way changes and protected folders.

## Why now
This is the setting you use most, and the reason for the whole change.

## Touches
- Docket's merge answer, which now reads settings
- The risk checklist: visual, hard to undo, named folders, new outside dependencies, size

## Leaves alone
- Projects that have not moved over
- Your Approve, which still wins whenever you give it

## How to check
On a scratch project set to "only for risky changes", a pull request that adds a dependency waits and says why. A plain bug fix merges.

## Risk or cost
It decides what merges without you. When docket can't tell, it asks you.

## Visual change
No

## Details
Decisions 6-11 (approval), 37, 38, 41, 44, 46.

Produces: the verdict reason "allowed by settings", with why.

- [ ] Spec acceptance checks 3, 5 and 6
- [ ] For any two rule sets, the stricter of the two never allows what either refuses, except the owner's exception for that ticket
- [ ] Lists combine: every risk tick and protected folder on either side applies
- [ ] A ticket's type, Visual change answer and one-way mark only get stricter after the build starts, unless the owner changes them

Spec: docket `docs/specs/project-settings.md`. Design pack: docket `docs/specs/project-settings.design.md`. Both approved in docket-q-b9f60f3566fe6a31; this breakdown in docket-q-8d5e012a7f6c8fcb.

## Notes
- 2026-12-25 docket: Backlog: Deferred by request
- 2026-12-25 user: 2026-12-25 coordinator t805, from docket-n0r.2's report: (1) the settings preview's open pull requests list is empty today (no local source of open pull requests); this ticket needs a real source when projects follow settings. (2) Rule copies are saved once and never replaced; the stricter-of-copy-and-current merge (decision 38) lands here. (3) Restore while current settings are unreadable is refused for now.
