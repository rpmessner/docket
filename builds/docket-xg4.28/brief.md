# Brief: docket-xg4.28

## This build
- Ticket: docket-xg4.28
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/boardsections on design/docket-xg4.28-board-sections
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): boardsections
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-xg4.28/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: picture options for the Board's epic overview in urgency order (Active, Cross-blocked, Idle, Outside epics, Finished) with Finished compact: 3 most recent one-line rows and 'Show all N', plus the expanded Finished list. Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-xg4.28.md
- the approved spec, which is only on a local branch: git show spec/docket-xg4.20-board-sections:docs/specs/board-sections.md (and any design pack beside it on that branch)
- crates/docket-window: the Board's epic overview sections and Finished rows as it renders today
- the design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-xg4.28

## Skills
- design-pack
- prototype
- ux-critique
- ui-patterns


## Decisions already made
- Prototype on a throwaway branch by changing the real view with made-up data, and capture the real window in headless sway at 1198 and 658. Don't draw pictures by hand.
- Order and behaviour are decided by the spec. Offer 2 named options only where the look is open (for example how a one-line Finished row reads and how 'Show all N' sits).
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
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-xg4.28 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-xg4.28 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.28 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/boardsections. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
