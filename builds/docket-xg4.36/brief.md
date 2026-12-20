# Brief: docket-xg4.36

## This build
- Ticket: docket-xg4.36
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/outsideids on design/docket-xg4.36-outside-ids
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): outsideids
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-xg4.36/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: picture the Board's outside-epic ticket rows with their IDs in the same ticket ID style as epic rows. Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-xg4.36.md
- crates/docket-window: board::standalone::tiles and board::Project::content (Theme::ticket_id_cached) as they render today
- the design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-xg4.36

## Skills
- design-pack
- prototype
- ux-critique
- ui-patterns


## Decisions already made
- Prototype on a throwaway branch with made-up data, and capture the real window in headless sway at 1198 and 658, dark and light. Don't draw pictures by hand.
- One option named 'Ticket ID font' using Theme::ticket_id_cached, against the before, with epic rows and outside-epic rows in the same picture. Offer a second only if the ID font's size or color would clash with the row (say why).
- Picture within 16 pictures, and include one 'before' of today's view saved as .pi/design/<ticket>/<first-change>/before.png.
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
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-xg4.36 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-xg4.36 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.36 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/outsideids. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
