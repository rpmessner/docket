---
id: docket-uba.7
title: "The board is the only flow: move every project over and delete the old one"
type: feature
status: closed
priority: 0
parent: docket-uba
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-30
close_reason: "Merged in #717"
---

## For you
The kanban board is simply what docket is. Installing this version moves every project onto it, All projects included. Home is the board, Triage and the Backlog page are gone, and there is no setting, command or per-project switch that brings the old flow back.

## Why now
The board merged in docket-uba.5 but stayed switched off behind an owner-only command, with the old flow still running beside it. The owner asked for a replacement and rejected having both.

## Touches
- Loading or installing converts any project without saved columns, using the existing preview mapping. Uncertain cards go to Backlog and are listed on docket-uba; they don't stop the move. docket-nwi.70 and docket-nwi.71 go to Backlog, as the owner answered in docket-q-893b2315d003d192.
- Delete `docket column switch`, the cutover gate, `DOCKET_SAVED_BOARD`, `saved_columns_view()` and every branch for a project that hasn't switched.
- Delete the old Home lanes, the Triage and Backlog pages, and the old Go, pause, hold, First and project parking controls, with `pickup.rs` and `ticket_state.rs` as docs/specs/flow.md says.
- Declare the consumer contract change, and update docs/coordinator.md, the README and any skills, dotfiles or foreman caller that still uses the old commands.

## Leaves alone
Open questions, steps, exact-commit merge approvals, running builds, slot limits and closed tickets' history.

## How to check
- In copies of every registered project, opening docket shows the board in each one and in All projects, with every open ticket on it once. No command is needed.
- Nothing starts by itself after the move: parked, paused and unscheduled work, form-engine's included, sits in Backlog.
- A search of the code finds no old-flow page, switch or setting.
- At the owner's usual narrow window width the board's columns are visible.

## Risk or cost
Large deletion, and every build start depends on it. Ticket files are saved in git, so a bad conversion can be restored. Install when no build is starting.

## Visual change
Specified
> let's merge the 'triage' and 'home' pages into one kanban board taht behaves like one and everything else flows downstream from that

## Notes
