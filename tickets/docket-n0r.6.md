---
id: docket-n0r.6
title: "Settings history, and settings that can’t be read"
type: feature
status: closed
priority: 2
parent: docket-n0r
blocked_by: ["docket-n0r.5"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-25
closed: 2026-12-27
close_reason: "Merged in #631: settings history in the details pane"
stage: "end"
---

## For you
The settings screen shows who changed what and lets you go back. It also tells you plainly when settings can't be read or changed somewhere else.

## Why now
Settings decide what merges without you, so a wrong or missing file must be obvious.

## Touches
- History and restore
- The "can't be read" and "changed elsewhere" states
- What an updated template would change, before it does

## Leaves alone
- Everyday editing
- Settings you changed yourself, when a template is updated

## How to check
Restore an earlier version and see it as a new entry. Damage a scratch project's file: the screen shows the last good copy, its age, and no Save.

## Risk or cost
Pictures come first.

## Visual change
Yes

## Details
Decisions 3, 40, 42, 43, 53.

```mermaid
stateDiagram-v2
  Viewing --> Unreadable: settings can't be read
  Unsaved --> Unreadable: settings can't be read
  Preview --> Unreadable: settings can't be read
  Unreadable --> Viewing: readable again
  Unreadable --> Unsaved: readable again, edits kept
```

- [ ] A save that finds newer settings shows a new preview and saves nothing
- [ ] With no good copy left, the screen says everything needs your Approve
- [ ] Empty history has its own words

Spec: docket `docs/specs/project-settings.md`. Design pack: docket `docs/specs/project-settings.design.md`. Both approved in docket-q-b9f60f3566fe6a31; this breakdown in docket-q-8d5e012a7f6c8fcb.

## Notes
- 2026-12-25 docket: Backlog: Deferred by request
