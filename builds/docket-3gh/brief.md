# Brief: docket-3gh

## This build
- Ticket: docket-3gh
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/mapledger on design/docket-3gh-map-ledger
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): mapledger
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-3gh/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: picture options for how the window's Go ledger shows a Go ticket whose work is a wayfinder map (kind map in `docket stalled`), naming its map instead of 'Nothing is working on this' and Stuck. Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-3gh.md
- tickets/docket-odc.md and its merged change (how `docket stalled` accounts kind map and names the map)
- crates/docket-window: the Go ledger rows and their copy as they render today
- the design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-3gh

## Skills
- design-pack
- prototype
- ux-critique
- ui-patterns


## Decisions already made
- Prototype on a throwaway branch with made-up data (a map epic with a Go research ticket under it, plus an ordinary stuck ticket and a building one for contrast), and capture the real window in headless sway at 1198 and 658, dark and light. Don't draw pictures by hand.
- Offer 2 named options for how a map-work row reads (for example its own 'Map' state with the map name, versus the normal row with 'Map work: <map>' in place of the stuck text). Use the ledger's existing words where they fit; flag new copy as a suggestion.
- Picture within 16 pictures, and include one 'before' saved as .pi/design/docket-3gh/<first-change>/before.png.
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
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-3gh images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-3gh report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-3gh --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/mapledger. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
