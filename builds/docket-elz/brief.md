# Brief: docket-elz

## This build
- Ticket: docket-elz
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/stagenodes on design/docket-elz-stage-nodes
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): stagenodes
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-elz/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: picture options for how a building ticket's factory stage shows on its graph node (and the epic map's building counts): a node in review, in correct, in try-it, a node whose last move was off the factory graph (marked), and a building node with no stage log (still 'Building'). Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-elz.md
- crates/docket-window: graph node rendering for building tickets and the epic map's building counts
- crates/docket-core loop_record.rs (how a build's stage log is read; stage names and the off-graph flag)
- the design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-elz

## Skills
- design-pack
- prototype
- ux-critique
- ui-patterns


## Decisions already made
- Prototype on a throwaway branch by changing the real node rendering with made-up tickets and stage logs, and capture the real window in headless sway. Don't draw pictures by hand.
- Offer 2 named options that differ in a way the owner can see (for example the stage replacing the Building label versus a stage chip beside it, and how the off-graph mark reads). Picture only states that differ between options, at most 8 states, and one picture of the epic map counts if it differs.
- Run ux-critique on each option and drop weak ones before reporting. Check node widths with long titles.
- Never commit to the base branch, push, publish or open a pull request.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-elz images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-elz report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-elz --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/stagenodes. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
