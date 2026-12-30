---
id: docket-uba.5
title: "Switch projects to the board and retire the old flow"
type: feature
status: closed
priority: 2
parent: docket-uba
blocked_by: ["docket-uba.2","docket-uba.4"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #705; the switch itself is owner-run and has not happened"
---

## For you
Each project switches to the board, after a preview, and the old flow (Go, pause, hold, First and the old state readers) is gone.

## Why now
Step 5 of docs/specs/flow.md, accepted by the owner in docket-q-0e0e562ab463831b.

## Touches
- The per-project switch, keeping live runs, open questions and merge receipts
- Removing Go, pauses, holds as a state, First, `pickup.rs` and the shown states in `ticket_state.rs`

## Leaves alone
- Closed tickets' history

## How to check
Preview and switch this repository. The owner resolves the uncertain cases, live work and open pull requests keep their columns, and replaying live-run and pull-request cases gives the same columns. Afterwards no command accepts Go, pause or hold.

## Risk or cost
High: one-way for each project once the old fields are removed. Only one system can start work during the switch.

## Visual change
No

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
- 2026-12-29 user: Coordinator t109m: owner instruction d40203ed9e16 on docket-uba is part of this build. Remove the 'Planning you're doing in chat' state: the planning match in crates/docket-core/src/ticket_state.rs and Target::Planning in ticket_state/blocked.rs. Add a test that an epic or planning map never gets its own card or shows as blocked or waiting on the owner, and check the docket-uba.2 board already does this. Don't patch the old Home page.
