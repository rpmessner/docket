---
id: docket-uba.11
title: "Foreman can save records, install and close a ticket without a coordinator"
type: feature
status: closed
priority: 0
parent: docket-uba
blocked_by: []
related: ["fm-2hj"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-30
closed: 2026-12-30
close_reason: "Merged in #713"
---

## For you
Foreman can take work all the way to usable without a coordinator: ticket changes get saved in git, new versions get installed, and a ticket reaches Done only after that.

## Why now
Foreman replaces the coordinators first. Saving ticket records, recording passed checks and closing after an install are jobs only a coordinator can do today.

## Touches
Docket's side of the connection only. Foreman does the git, pull request and install work.
- A merge ask can say which checks passed at that commit, and docket records them as `docket pull record-gate` does now. In a project whose type needs no owner approval, docket then answers `approved` at once.
- A run can ask to merge a pull request that holds only ticket records. Docket applies its existing `records_only` rule and answers at once. This must not void the approval of any open pull request.
- A run whose project has a step after merging, such as an install, can finish after that step and close its ticket. Today docket leaves it in Review for a coordinator.
- Use new fields on existing messages. Foreman still calls no docket command except `docket connect`.
- `docs/specs/foreman.md`, the schema and the recorded conversations.

## Leaves alone
The six messages: no seventh one. Which projects need the owner's approval, protected paths and one-way changes. The owner's window. No new script.

## How to check
- In a scratch project set to Prototyping, a merge ask with passed checks is approved with no owner action. Without them, or with a failed check, it isn't.
- In a Production project the same ask still waits for the owner.
- A pull request holding only ticket records is approved at once. Add one code file and it isn't.
- A run in a project with an install step closes its ticket only after the step is reported done.

## Risk or cost
High. This decides what merges without the owner, so it needs a separate review.

## Visual change
No

## Notes
