# Brief: docket-xg4.33

## This build
- Ticket: docket-xg4.33
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/hidedone on design/docket-xg4.33-hide-done
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): hidedone
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-xg4.33/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: picture options for the Board's Done toggle (and Blocked only) so its label and active look agree: it never looks switched on under a label that says to hide. Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-xg4.33.md
- crates/docket-window: board_heading and the Hide Done / Blocked only toggles as they render today
- the design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-xg4.33

## Skills
- design-pack
- prototype
- ux-critique
- ui-patterns


## Decisions already made
- Prototype on a throwaway branch with made-up tickets including Done ones, and capture the real window in headless sway at 1198, dark and light. Don't draw pictures by hand.
- Offer 2 named options (for example a 'Show Done' toggle highlighted when Done shows, versus a two-state segmented 'Open | All' control). Picture each with Done shown and hidden, and Blocked only on, within 16 pictures, plus one 'before' of today's board saved as .pi/design/docket-xg4.33/<first-change>/before.png.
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
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-xg4.33 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-xg4.33 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.33 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/hidedone. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
