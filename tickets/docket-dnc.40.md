---
id: docket-dnc.40
title: "Notices reach a repo's live coordinator, and a dead address is visible"
type: bug
status: open
priority: 1
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: null
close_reason: null
---

## Problem
2026-12-13: the owner set Go on five tickets in a repo and started a new coordinator session there; nothing happened. The config's `[coordinators]` entry named a terminal address whose session had ended, the new session had a different address, and the window showed no sign that its wake-ups had no reader. A terminal address changes whenever a coordinator session is recreated, so a stored address goes stale by design.

## Acceptance
- [ ] The window and CLI find a repo's coordinator as the live Herdr terminal labelled role=coordinator whose working folder is that repo's main checkout; the configured address is a fallback, and the global coordinator the last resort
- [ ] When a new coordinator appears for a repo, it receives one wake-up for go-marked tickets that are ready and were never delivered
- [ ] When no live coordinator can be reached for a repo that has go-marked ready tickets or undelivered answers, the window says so where the owner looks (the repo button and the Builds line), with the reason, and `docket check` and `docket ui state` report it
- [ ] Two live terminals labelled coordinator for one repo is reported, not guessed
- [ ] Without Herdr everything else still works
- [ ] README: how to start a coordinator (label, folder, first command)
