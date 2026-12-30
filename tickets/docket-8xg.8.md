---
id: docket-8xg.8
title: "Triage shows only the selected project"
type: bug
status: closed
priority: 2
parent: docket-8xg
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #679: Triage shows only the selected project"
---

## For you
With one project selected, Triage shows only that project in First, In turn and Paused. With All projects selected, it shows everything, as it does now.

## How to check
1. Select docket in the Projects menu and open Triage: every card and column count is for docket only.
2. Switch to another project with Triage open: the cards change with it, and the selected card is one from that project.
3. Select All projects: every project is back, in the same order as before.
4. With docket selected, select a card that waits for work in another project: that work is still named under what it waits for.
5. With docket selected, move a First card up or down: it passes the next docket card shown, and the other projects keep their order in the full list.

## Visual change
Specified
> the triage view doens't respect what project we've got selected

## Details
`Shell::triage_projects` in `crates/docket-window/src/triage_page.rs` walks every active project and never checks the selection. Home does this with `home_scope()` in `crates/docket-window/src/home.rs`.

Limit the cards and counts to the selected project, not the data they are worked out from. The First list is one list for the whole machine (spec decision 1), and blockers cross projects (decision 2), so reasons, places and dependencies still need every project. A First card keeps its place number from the full list, as the approved mockup does with "docket only" chosen in its projects switch.

`triage_sources` is also used by `triage_lookup` and by the first and pause controls on a ticket page, so do not just filter it there.

- [ ] A window test covers one project, switching project, and All projects
- [ ] A window test covers a blocker in another project while one project is selected

Spec: `docs/specs/triage.md`. Layout B, approved in docket-q-db5bb66eb61e8e7a.

## Notes
