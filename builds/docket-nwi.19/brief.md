# Brief: docket-nwi.19

## This build
- Ticket: docket-nwi.19
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/projorder on design/docket-nwi.19-project-order
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): projorder
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-nwi.19/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: picture options for the project menu's order control, one picture per state in the ticket's acceptance list (unparked rows numbered with Move up and Move down beside Park and Pin, first and last rows' disabled buttons, one unparked project with no move buttons, unlisted projects after the ordered ones, the save error under the row, parked group unchanged). Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-nwi.19.md (acceptance lists every state and its copy)
- docs/specs/build-slots.md and docs/specs/build-slots.design.md, UI section 'Project order'
- crates/docket-window: the project menu with Park and Pin as it renders today
- the design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-nwi.19

## Skills
- design-pack
- prototype
- ux-critique
- ui-patterns


## Decisions already made
- Prototype on a throwaway branch by changing the real menu rendering with made-up projects, and capture the real window in headless sway. Don't draw pictures by hand.
- Offer 2 named options that differ in a way the owner can see (for example arrow buttons versus Move up/Move down words, or where the place number sits). Picture only the states that differ between options, one picture per option per state, at most 7 states, so the question stays within 16 pictures; list states that look the same in both in the report without pictures. Run ux-critique on each option and drop weak ones before reporting.
- Name each state with a short slug (for example numbered, first-last, single, unlisted, error) and save the PNGs as .pi/design/docket-nwi.19/<state-slug>/<option-slug>.png: every picture is a distinct file.
- Copy per the ticket; flag any copy you'd change as a separate suggestion, not inside an option.
- Send '[docket-nwi.19 images] <folder>'. The coordinator pushes them to pr-assets and sends you the commit; then write the report with one Image line per picture.
- Never commit to the base branch, push, publish or open a pull request.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Leave the PNGs in .pi/design/<ticket>/<option>/<state>.png, send `[docket-nwi.19 images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-nwi.19 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.19 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/projorder. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
