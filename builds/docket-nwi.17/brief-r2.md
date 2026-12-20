# Brief: docket-nwi.17

## This build
- Ticket: docket-nwi.17
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/slotrows on feat/docket-nwi.17-slot-rows
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): slotrows
- Base: 4693bad7efdc9ee4b565583aa5f06f3c77869b36
- Report: ~/dev/utils/docket/builds/docket-nwi.17/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build the picked design for the Go queue rows showing slot state: option 'Detail under ticket' from design question docket-q-c343bfc2895ad81b, matching its pictures, against real data.


## Read first
- tickets/docket-nwi.17.md
- builds/docket-nwi.17/report.md and its evidence (the design round, prototype at the retired design tip 3e40455c)
- docket question show docket-q-c343bfc2895ad81b (the picked option's pictures)
- crates/docket-window: the Go queue rows; crates/docket-core slots capacity (next, granted, waiting)
- AGENTS.md (headless sway for captures, never the owner's desktop)


## Tickets
docket-nwi.17

## Skills
- tdd
- verify-before-claiming
- ux-critique


## Decisions already made
- Build 'Detail under ticket' as pictured; port the logic from the prototype, not its throwaway fixture.
- The slot detail comes from docket capacity's reading (granted, waiting with who is ahead), not the window's own pickup count.
- Capture after pictures at the same widths and themes as the design round, for the PR.
- Window tests at the existing seams.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-nwi.17 docket-q-c343bfc2895ad81b 93f17026a39c201b87b587767a42e1eda21826f5ebdc595f0642b55f55c7c980 Detail under ticket


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.17 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-nwi.17 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.17 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/slotrows. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
