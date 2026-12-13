---
id: docket-dnc.40
title: "Notices reach a repo's live coordinator, and a dead address is visible"
type: bug
status: closed
priority: 1
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "docket finds a repo's coordinator from live Herdr terminals (label, then the single agent session in the main checkout, then config); one catch-up wake-up; the window warns when nobody is reachable; answers follow one rule in window and CLI; gate passes."
---

## Problem
2026-12-13: the owner set Go on five tickets in a repo and started a new coordinator session there; nothing happened. The config's `[coordinators]` entry named a terminal address whose session had ended, the new session had a different address, and the window showed no sign that its wake-ups had no reader. A terminal address changes whenever a coordinator session is recreated, so a stored address goes stale by design.

## Acceptance
- [ ] The window and CLI find a repo's coordinator as the live Herdr terminal labelled role=coordinator whose working folder is that repo's main checkout; the configured address is a fallback, and the global coordinator the last resort
- [ ] With no labelled terminal, the single agent session open in the repo's main checkout (no ticket label, no parent terminal) is the coordinator, so the owner starts one by opening a session in the folder: no config edit and no label by hand (owner, 2026-12-13: "I'm not going to manually edit a toml file every time I launch a coordinator")
- [ ] When a new coordinator appears for a repo, it receives one wake-up for go-marked tickets that are ready and were never delivered
- [ ] When no live coordinator can be reached for a repo that has go-marked ready tickets or undelivered answers, the window says so where the owner looks (the repo button and the Builds line), with the reason, and `docket check` and `docket ui state` report it
- [ ] Two live terminals labelled coordinator for one repo is reported, not guessed
- [ ] Without Herdr everything else still works
- [ ] README: how to start a coordinator (label, folder, first command)
