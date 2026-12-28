---
id: docket-n0r.8
title: "Add your own steps to a project"
type: feature
status: closed
priority: 2
parent: docket-n0r
blocked_by: ["docket-n0r.5","sk-04s.5"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-25
closed: 2026-12-28
close_reason: "Merged in #654: custom project steps"
stage: "review"
---

## For you
You can add your own steps to a project's path, such as building samples before the pull request or installing after the merge.

## Why now
Some projects need a step of their own, and today it can only be written instructions for an agent.

## Touches
- Adding, changing and removing steps on the settings screen
- What the screen and the ticket show when a step fails

## Leaves alone
- Docket's own stages
- Release targets, which come in part three

## How to check
Add a step on a scratch project and start a ticket: its result shows on the ticket. Make it fail and see what you are told.

## Risk or cost
The form has not been drawn yet, so pictures come first.

## Visual change
Yes

## Details
Decisions 13, 14, 16 (install wording).

- [ ] States pictured: no steps, adding, a missing or invalid field, passed, failed, ran out of time
- [ ] A project whose install is written instructions says so until the owner replaces it with a step

Spec: docket `docs/specs/project-settings.md`. Design pack: docket `docs/specs/project-settings.design.md`. Both approved in docket-q-b9f60f3566fe6a31; this breakdown in docket-q-8d5e012a7f6c8fcb.

## Notes
- 2026-12-25 docket: Backlog: Deferred by request
- 2026-12-25 user: 2026-12-25 coordinator t805, from docket-n0r.2's report: custom steps are in the stored format and the preview (added = stricter, removed or changed = looser), but no command adds one yet; this ticket adds it.
