# Brief: docket-xsb

## This build
- Ticket: docket-xsb
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/xsbbuttons on design/docket-xsb-light-buttons
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): xsbbuttons
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-xsb/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: picture options for giving a question card's 'Ask for more evidence' and 'Not now' buttons a visible control edge in light mode, with dark mode unchanged. Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-xsb.md
- crates/docket-window: the question card's button group and the light and dark theme tokens it uses
- the design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-xsb

## Skills
- design-pack
- prototype
- ux-critique


## Decisions already made
- Prototype on a throwaway branch by changing the real rendering, and capture the real window in headless sway with a made-up question card at 1198 and 658 widths, light theme. Don't draw pictures by hand.
- Offer 2 named options (for example a bordered joined group matching 'Send answer', or a filled secondary surface). Picture each option at light-1198 and light-658, plus one dark-1198 picture per option only if dark changes. Measure each edge's contrast against the card (at least 3:1) and put the numbers in the report.
- Also capture one 'before' at light-1198 from the current tip, saved as .pi/design/docket-xsb/light-1198/before.png.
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
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-xsb images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-xsb report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xsb --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/xsbbuttons. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
