# Brief: docket-xg4.35

## This build
- Ticket: docket-xg4.35
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/prcardband on design/docket-xg4.35-pr-card-band
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): prcardband
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-xg4.35/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: picture the pull request card ending just below its last line, without the empty band under its action row or note, in the per-repo Pull requests list and the All projects one. Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-xg4.35.md
- crates/docket-window: the shared pull request card (padding, min height) as it renders today
- the design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-xg4.35

## Skills
- design-pack
- prototype
- ux-critique
- ui-patterns


## Decisions already made
- Prototype on a throwaway branch with made-up data, and capture the real window in headless sway at 1198 and 658, dark and light. Don't draw pictures by hand.
- Find out where the band comes from (min height, fixed padding, a reserved row) and say so in the report. If there's only one sensible fix, picture one option named 'Fitted' against the before; offer a second only if a real choice exists (for example whether cards in a list keep equal heights). Include cards with and without the 'Send back is available only for blockers' note.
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
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-xg4.35 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-xg4.35 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.35 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/prcardband. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
