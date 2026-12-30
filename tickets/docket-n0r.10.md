---
id: docket-n0r.10
title: "Move projects over to settings"
type: feature
status: closed
priority: 2
parent: docket-n0r
blocked_by: ["docket-n0r.4","docket-n0r.5","fm-0v5.31","sk-04s.10","sk-04s.3","sk-04s.4"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-25
closed: 2026-12-28
close_reason: "Merged in #648: move a project between types, compare and return"
stage: "end"
---

## For you
Your projects move from types to settings one at a time. You see before and after for each, and nothing switches until you confirm.

## Why now
This is when the settings start to count for real projects.

## Touches
- A before-and-after view for each project, with a confirm button
- New projects, which start from Production
- The type button, removed once every project has moved

## Leaves alone
- How each project works on the day it moves
- Projects you have not confirmed, which keep using their type

## How to check
Open the view for one project: before and after say the same thing. Confirm, start a ticket, and see it do what "What will happen" said.

## Risk or cost
The step where a mistake would reach real work. Going back to the type stays possible until the last project has moved.

## Visual change
Yes

## Details
Decisions 2, 47, 48, 49.

- [ ] Spec acceptance checks 1 and 11, for every tracked project
- [ ] A project whose type can't be read moves over as Production, and the view says so
- [ ] Extra protected folders move with the project
- [ ] The screen says whether the runner or the coordinator handles the project
- [ ] States pictured: not moved, before and after, a difference found (no confirm button), moved

Spec: docket `docs/specs/project-settings.md`. Design pack: docket `docs/specs/project-settings.design.md`. Both approved in docket-q-b9f60f3566fe6a31; this breakdown in docket-q-8d5e012a7f6c8fcb.

## Notes
- 2026-12-25 docket: Backlog: Deferred by request
- 2026-12-25 user: From docket-n0r.3 (coordinator t805): a project follows settings when the guarded marker <data>/settings/projects/<project>/follows exists (core Store::follows()). n0r.3 adds no command to write it; this ticket's confirm step writes it after the before/after view. n0r.3's report names the exact path and format.
- 2026-12-26 user: From sk-04s.9 (skills t82n): 'docket repo rules <ticket> --json' (answer.stages[try-it].applies) is the field close-out will read to skip try-it by settings. Today repo rules builds Settings from the type's policy (pull::receipt::project_settings), not the saved settings document. Moving a project over must make repo rules (and pull show) read the followed document, or settings-skipped stages won't take effect.
