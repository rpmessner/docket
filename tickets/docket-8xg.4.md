---
id: docket-8xg.4
title: "Drag cards, and open an epic to its tickets"
type: feature
status: closed
priority: 2
parent: docket-8xg
blocked_by: ["docket-8xg.3"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: 2026-12-28
close_reason: "Merged in #674: Triage drag, and epics open to their tickets"
---

## For you
Drag a card between columns or up and down your First list. Open an epic to put one of its tickets first, or pause just that one.

## Why now
Buttons work already; this makes sorting a lot of work quick.

## Touches
- The Triage page

## Leaves alone
- What First and Pause do

## How to check
Drag an epic to Paused: the same question appears as with the button. Open another epic and put one of its tickets first.

## Risk or cost
Small to medium. You pick from pictures before it is built.

## Visual change
Yes

## Details
Decisions 11 and 19.

- [ ] A drop that can't be saved puts the card back and says so
- [ ] Escape cancels a drag
- [ ] A ticket put first inside a paused epic runs while the rest stays paused
- [ ] Works in All projects and in one project

Spec: `docs/specs/triage.md`. Design pack: `docs/specs/triage.design.md`. Both approved in docket-q-31b764eee673995b; this breakdown in docket-q-5d97aacdb7750363. Layout B, three columns, picked in docket-q-db5bb66eb61e8e7a.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
