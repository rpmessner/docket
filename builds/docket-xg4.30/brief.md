# Brief: docket-xg4.30

## This build
- Ticket: docket-xg4.30
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/timelinerows on design/docket-xg4.30-timeline
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): timelinerows
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-xg4.30/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: picture options for the Timeline with aligned titles (approval on line two), the one-line legend header with the one-commit note in its tip, and day cells in three fills (Commit, Idle, No activity) with Created, Status since and Last note as one dot named in the day tip, at 3:1 contrast. Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-xg4.30.md
- the approved spec, which is only on a local branch: git show spec/docket-xg4.22-timeline:docs/specs/timeline-rows.md (and any design pack beside it on that branch)
- crates/docket-window: the Timeline rows, header, legend and day cells as it renders today
- the design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-xg4.30

## Skills
- design-pack
- prototype
- ux-critique
- ui-patterns


## Decisions already made
- Prototype on a throwaway branch by changing the real view with made-up data, and capture the real window in headless sway at 1198 and 658. Don't draw pictures by hand.
- The structure is decided by the spec. Offer 2 named options only where the look is open (for example the three fills and the dot). Measure each fill's contrast and put the numbers in the report. Include one picture with a day tip open.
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
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-xg4.30 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-xg4.30 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.30 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/timelinerows. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
