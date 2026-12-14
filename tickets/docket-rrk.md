---
id: docket-rrk
title: "Window ticket edits: check warns when one sits uncommitted, and the coordinator routine to publish them"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-u0k
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "docket check warns on main checkout ticket edits uncommitted for more than a day; coordinator routine and spec decision 47 added; gate exits 0 merged with e1e3c10"
---

## Why
Owner decision docket-q-2b2fe57af7d787e2 (2026-12-14): ticket edits made in the window (Backlog, Bring back, Still wanted, Close stale) are published by the repo coordinator in a records pull request; `docket check` warns on old ones.

## What to build
- `docket check` warns when a ticket file in the main checkout has uncommitted changes older than a day, naming the ticket.
- `docs/coordinator.md`: at every wake the coordinator looks for such edits and publishes them in a small records pull request into the integration branch.

## Acceptance
- [ ] A ticket file changed in the main checkout more than a day ago and not committed produces one warning naming it; a fresh edit does not
- [ ] The warning is in the JSON report and does not make check fail
- [ ] docs/coordinator.md has the routine
