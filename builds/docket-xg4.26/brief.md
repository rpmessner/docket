# Brief: docket-xg4.26

## This build
- Ticket: docket-xg4.26
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/graphfit on design/docket-xg4.26-graph-fit
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): graphfit
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-xg4.26/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: picture options for the Graph's two-row toolbar with the full epic title and the opening view of a large epic (at the readable floor, panned to the nodes needing attention), plus ID-only nodes below the floor after Fit. Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-xg4.26.md
- the approved spec, which is only on a local branch: git show spec/docket-xg4.18-graph-fit:docs/specs/graph-fit.md (and any design pack beside it on that branch)
- crates/docket-window: the Graph camera, node rendering and toolbar as they render today
- the design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-xg4.26

## Skills
- design-pack
- prototype
- ux-critique
- ui-patterns


## Decisions already made
- Prototype on a throwaway branch by changing the real Graph with a made-up large epic (about 40 tickets, a few blocked or stalled) and a 40-character epic title, and capture the real window in headless sway at 1198 and 658. Don't draw pictures by hand.
- The floor, pan and Fit behaviour are decided by the spec. Offer 2 named options only where the spec leaves the look open (for example how the two toolbar rows split their controls, and how ID-only nodes look). Picture only states that differ between options, within 16 pictures, and include one 'before' of today's Graph opening a large epic.
- Use the spec's words exactly; flag any copy you'd change as a separate suggestion.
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
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-xg4.26 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-xg4.26 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.26 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/graphfit. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
