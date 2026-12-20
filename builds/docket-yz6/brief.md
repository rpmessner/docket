# Brief: docket-yz6

## This build
- Ticket: docket-yz6
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/unreadablehold on design/docket-yz6-unreadable-hold
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): unreadablehold
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-yz6/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: picture options for how the window shows a ticket whose hold (or Go mark, question or step) was written by a newer docket and can't be read: the rest of the project loads, only that ticket's record is marked unreadable, and the window says to update. Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-yz6.md
- crates/docket-window: the Board, the ticket reader and the Questions list for a project with one unreadable per-ticket record as it renders today
- the design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-yz6

## Skills
- design-pack
- prototype
- ux-critique
- ui-patterns


## Decisions already made
- Prototype on a throwaway branch by changing the real view with made-up data, and capture the real window in headless sway at 1198 and 658. Don't draw pictures by hand.
- Offer 2 named options for where and how the unreadable mark and the 'update docket' message show (for example a mark on the ticket row plus a line in its reader, versus one project-level notice naming the ticket). Picture Board, reader and Questions where they differ.
- Picture only states that differ between options, within 16 pictures, and include one 'before' of today's view, saved as .pi/design/<ticket>/<first-change>/before.png.
- Use the spec's or ticket's words exactly; flag any copy you'd change as a separate suggestion.
- Commit any throwaway prototype source on your design branch before reporting so the worktree is clean.
- Never push, publish or open a pull request.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-yz6 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-yz6 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-yz6 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/unreadablehold. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
