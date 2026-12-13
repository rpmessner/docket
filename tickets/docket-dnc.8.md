---
id: docket-dnc.8
title: "Window: Graph screen"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: ["docket-dnc.7"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #25: graph screen with layered layout, pan, zoom, selection and epic stepping; gate passes combined with the board; Ryan tried it in the window before merging"
---

## What to build
The Graph screen (decision 23) drawing the core's graph model: layered left to right, right-angle edges with rounded corners, solid lines with an arrowhead at the receiving ticket, grey when the blocker is closed and the blocked colour when open; click highlights a ticket's edges and fades the rest; drag pans; scroll zooms 25% to 300% keeping the point under the cursor fixed.

## Acceptance
- [ ] State: a repo with no epics shows "This repo has no epics. Tickets without a parent are on the Dashboard."
- [ ] The largest epic's graph has no edge crossing a card
- [ ] Pan, zoom limits and zoom anchoring have tests on the view state
- [ ] Ryan checks it against the prototype

Spec: docs/specs/docket.md (approved 2026-12-12). Design pack: docs/specs/docket.design.md.
