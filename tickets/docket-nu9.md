---
id: docket-nu9
title: "Apply the work-branch merge rules to any project whose work branch isn't its default branch"
type: task
status: closed
priority: 2
parent: null
blocked_by: ["docket-a03"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-19
close_reason: "Merged as pull request 389."
stage: "end"
---

## For you
The rules that today apply only to linked repos (only docket-recorded pull requests can be approved; only pull requests into the work branch can be approved or merged) also apply to any project whose work branch is not its default branch, with the refusal shown in the window, in docket pull show and in the guard.
## Why now
Requested from another machine's project moving off the linked-repo setup: its default branch is production, and nothing should merge there from docket.
## Touches
The rule checks keyed on is_linked() in the receipt store, docket pull show, the window's pull request cards, and verify-merge's model.
## Leaves alone
Projects whose work branch is their default branch; rule 5 (passing checks, latest work branch) stays linked-only unless the builder shows it applies the same way.
## How to check
In a scratch repo with a separate work branch: approving a pull request into the default branch is refused in the window and in docket pull show; an unrecorded pull request is refused; verify-merge passes with the new cases.
## Risk or cost
Medium: merge rules; must not refuse today's normal projects.
## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
- 2026-12-19 user: From docket-a03's report: take nu9's work-branch target from Repository::branches so it sees a03's local registration (docket work-branch). Today the target and recording checks are linked-only.
