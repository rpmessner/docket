# Brief: docket-yxv

## This build
- Ticket: docket-yxv
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-yxv-graph-lines on design/docket-yxv-graph-lines
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-yxv-graph-lines
- Base: 72d3ad7662d28d4fcd24d9de359dd894ee4e8f97
- Report: ~/dev/utils/docket/builds/docket-yxv/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Design question for docket-yxv from the owner-chat's ready mockups (instruction c7e0c606e526): no prototype session runs. The coordinator places the three mockups, publishes them and files the question.


## Read first
- `docket show docket-yxv` in `~/dev/utils/docket`.


## Tickets
docket-yxv

## Skills
- None: no code.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Mockups drawn by owner-chat from the real docket-nwi and docket-n0r graphs; they show only docket ticket titles.


## Scope and boundaries
No session is started. Nothing is committed or published from this branch.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Write nothing and commit nothing.
- The three mockups are already placed, untracked: `.pi/design/docket-yxv/graph-lines/today.png`, `option-a.png`, `option-b.png`. The draft report is already at the recorded Report path.
- Send `[docket-yxv images] .pi/design/docket-yxv/graph-lines` to the coordinator, with one line per picture (today.png before, option-a.png A recommended, option-b.png B).
- When the coordinator returns the Image: lines, add them to the report in the order given and send `[docket-yxv report] PATH`. Then stop.
