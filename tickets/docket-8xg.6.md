---
id: docket-8xg.6
title: "Triage replaces Timeline"
type: feature
status: closed
priority: 2
parent: docket-8xg
blocked_by: ["docket-8xg.4","docket-8xg.5"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: 2026-12-29
close_reason: "Merged in #678: Timeline removed; Triage card menu with Undo"
---

## For you
Timeline goes away. Move to Backlog and Close as stale move to a menu on the selected Triage card, and Still wanted leaves the window.

## Why now
You get little from Timeline, and Triage now does its useful parts.

## Touches
- The Timeline tab and its code
- The Triage card's menu
- The README

## Leaves alone
- `docket triage`, which keeps all its actions

## How to check
Timeline is gone, on this machine and on another machine's tab. You can still move a ticket to Backlog or close it as stale, with Undo.

## Risk or cost
Small. There is no switch back to Timeline. You pick from pictures before it is built.

## Visual change
Yes

## Details
Decision 22.

- [ ] A window that was last on Timeline opens on Triage
- [ ] No unused Timeline code or commands are left
- [ ] The README describes Triage and Pause

Spec: `docs/specs/triage.md`. Design pack: `docs/specs/triage.design.md`. Both approved in docket-q-31b764eee673995b; this breakdown in docket-q-5d97aacdb7750363. Layout B, three columns, picked in docket-q-db5bb66eb61e8e7a.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
