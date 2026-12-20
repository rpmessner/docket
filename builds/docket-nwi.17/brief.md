# Brief: docket-nwi.17

## This build
- Ticket: docket-nwi.17
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/slotrows on design/docket-nwi.17-slot-rows
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): slotrows
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-nwi.17/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round: picture options for the window's Go queue rows showing slot state, one picture per row state in the ticket's acceptance list (waiting new start with place in line, waiting design round, waiting fix round, granted with start-by, lapsed, running without a grant, plus the unchanged loading, error, empty and parked states). Mockups only: no product code merged, nothing published.


## Read first
- tickets/docket-nwi.17.md (acceptance lists every state and its copy, and the coordinator note on ready notices)
- docs/specs/build-slots.md and docs/specs/build-slots.design.md, UI section 'Go queue rows'
- crates/docket-window/src/go (pickup.rs, the Go queue row rendering) and how rows read today
- docket capacity --json (the slot queue the rows will read: waiting[] with place and ahead, granted[] with start_by)
- the design-pack, ux-critique and ui-patterns skills
- AGENTS.md (headless sway for captures, never the owner's desktop; made-up data only)


## Tickets
docket-nwi.17

## Skills
- design-pack
- prototype
- ux-critique
- ui-patterns


## Decisions already made
- Prototype on a throwaway branch by changing the real row rendering with made-up queue data, and capture the real window in headless sway. Don't draw pictures by hand.
- Offer 2 or 3 named options that differ in a way the owner can see (for example where the place-in-line line sits, and how the warning for running without a grant reads), each pictured for every state. Run ux-critique on each and drop weak options before reporting.
- Copy per the ticket; flag any copy you'd change as a separate suggestion, not inside an option.
- Push captures to the pr-assets branch per closeout step 3 and list each image's pinned URL in the report with its option and state.
- Never commit to the base branch, publish or open a pull request.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.17 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-nwi.17 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.17 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/slotrows. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
