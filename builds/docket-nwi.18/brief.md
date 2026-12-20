# Brief: docket-nwi.18

## This build
- Ticket: docket-nwi.18
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/buildsmenu on design/docket-nwi.18-builds-menu
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): buildsmenu
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-nwi.18/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: picture options for the window's Builds menu showing total, guaranteed and shared slots, one picture per state in the ticket's acceptance list (indicator with running, granted and waiting; full; lent; title 'Builds: 8' and unset; the open panel with Total, Guaranteed and Shared; more projects than slots; loading and error unchanged). Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-nwi.18.md (acceptance lists every state and its copy)
- docs/specs/build-slots.md and docs/specs/build-slots.design.md, UI section 'Builds menu'
- crates/docket-window: the Builds menu and its indicator as they render today
- docket capacity --json (total, guaranteed, shared, running, granted, waiting)
- the design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-nwi.18

## Skills
- design-pack
- prototype
- ux-critique
- ui-patterns


## Decisions already made
- Prototype on a throwaway branch by changing the real menu rendering with made-up numbers, and capture the real window in headless sway. Don't draw pictures by hand.
- Offer 2 named options that differ in a way the owner can see (for example how Guaranteed and Shared sit in the panel, and how the indicator reads when full or lent), each pictured for every state that differs between them. States that render the same in both options are pictured once and shared. Keep the whole question within 16 distinct pictures. Run ux-critique on each option and drop weak ones before reporting.
- Copy per the ticket; flag any copy you'd change as a separate suggestion, not inside an option.
- Leave the PNGs in .pi/design/docket-nwi.18/<option>/<state>.png and send '[docket-nwi.18 images] <folder>'. The coordinator pushes them to pr-assets and sends you the commit; then write the report with one Image line per picture.
- Never commit to the base branch, push, publish or open a pull request.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.18 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-nwi.18 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.18 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/buildsmenu. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
