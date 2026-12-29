---
id: docket-n0r.5
title: "Project settings screen"
type: feature
status: closed
priority: 2
parent: docket-n0r
blocked_by: ["docket-n0r.3"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-25
closed: 2026-12-26
close_reason: "Projects menu option B (two lines, icons on hover, drag) and the project settings screen; merged in #624"
stage: "end"
---

## For you
Each project has a settings screen that shows the path a ticket takes. Pick a step to change it, see what will happen, then preview and save.

## Why now
This is what you asked for: seeing and changing the stages and approvals in one place.

## Touches
- A new screen, opened from the Projects menu
- The path of stages, each step's settings and the "What will happen" examples
- The unsaved-changes bar and the preview

## Leaves alone
- The type button, which stays until every project has moved over
- Checks, releases and notices, which show what happens today without controls

## How to check
Open settings for a scratch project, set Approve to "Always", read the preview, save, and see the examples match. Try it in a narrow window too.

## Risk or cost
A large new screen. You see pictures of every state before it is built, wide and narrow, light and dark.

## Visual change
Yes

## Details
Decisions 1, 5, 16 (install wording), 31 (read-only branches), 43, 47, 51-55. Layout D, picked in docket-q-375584c9ba986faf.

```mermaid
stateDiagram-v2
  Viewing --> Unsaved: you change a setting
  Unsaved --> Viewing: you discard
  Unsaved --> Preview: you press Preview and save
  Preview --> Viewing: you save
  Preview --> Unsaved: you keep editing or saving fails, edits kept
```

- [ ] States pictured and built with the spec's words (decision 53): loading, new project, everyday, unsaved, preview, saving failed, saved on this machine only
- [ ] The first example stays visible while a setting changes, also in a short window
- [ ] Every control works by keyboard
- [ ] No real project can switch to settings here; that comes with moving over

Spec: docket `docs/specs/project-settings.md`. Design pack: docket `docs/specs/project-settings.design.md`. Both approved in docket-q-b9f60f3566fe6a31; this breakdown in docket-q-8d5e012a7f6c8fcb.

## Notes
- 2026-12-25 docket: Backlog: Deferred by request
- 2026-12-26 user: From docket-n0r.4 (coordinator t805): a ticket that settings started (started_by: settings) shows in the window like a ticket with no Go, as a placeholder. This screen's build decides how a settings start looks; it must never read as the owner's Go.
- 2026-12-26 user: Owner picked menu option B (docket-q-8f759ba1e7de5367). Per the owner's round 1 answer the type dropdown leaves the Projects menu, overriding 'the type button stays': a project's type is its template, shown as 'Starts from' and changed on the settings screen. Build brief: /tmp/claude-1000/s/897114023771/scratchpad/n0r5-build-fills.md (waiting for a slot).
- 2026-12-26 user: Build question (t882): non-following projects keep today's type change, moved from the menu onto the settings screen ('Starts from' row + 'Change type' with the loosening confirm); following projects edit the template via unsaved/preview/save. Coordinator chose A: keeps working behavior, matches the owner's 'dropdown goes away'. Captured as an extra picture for the owner at PR review.
- 2026-12-26 user: Reviewed (pass, round 4). Publish waits for docket-cfm (flaky gate_locks test fix).
