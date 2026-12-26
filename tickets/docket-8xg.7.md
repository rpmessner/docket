---
id: docket-8xg.7
title: "Turn the paused code moves into real pauses"
type: task
status: deferred
priority: 2
parent: docket-8xg
blocked_by: ["docket-8xg.1"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: null
close_reason: null
---

## For you
The 28 code moves you paused on 26 December become real pauses that end when docket and dotfiles are on foreman's runner.

## Why now
They are held back by extra blockers today, because docket couldn't pause them.

## Touches
- The tickets listed in builds/docket-n0r/pause.md, in four projects

## Leaves alone
- Your approval on them
- When they come back

## How to check
The code moves show as paused until fm-0v5.13 is done, and the extra blockers are gone.

## Risk or cost
Small. If a blocker went before its pause was set, a code move could start early, so the pause comes first.

## Visual change
No

## Details
Decision 26. Only the owner can pause, so ask on a card before changing anything, and file the pause as an owner step.

- [ ] Skip this and say so if fm-0v5.13 has already closed
- [ ] fm-0v5.13 is removed as a blocker only from the 13 tickets it was added to: docket-q9m.3 to .6, dot-uef.1 to .4, fm-lvf.1 to .5

Spec: `docs/specs/triage.md`. Design pack: `docs/specs/triage.design.md`. Both approved in docket-q-31b764eee673995b; this breakdown in docket-q-5d97aacdb7750363. Layout B, three columns, picked in docket-q-db5bb66eb61e8e7a.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
