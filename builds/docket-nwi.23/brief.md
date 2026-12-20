# Brief: docket-nwi.23

## This build
- Ticket: docket-nwi.23
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/idlegrant on feat/docket-nwi.23-idle-grant
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): idlegrant
- Base: 793ad20291e89ba9098e58b966c2a83f140f1ef5
- Report: ~/dev/utils/docket/builds/docket-nwi.23/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A build that starts on its grant uses that grant even if its turn ends before docket's next read: any live terminal labelled with the granted ticket, in any turn state, counts as the grant's start, so no lapse and no project pause. Exactly the ticket's How to check.


## Read first
- tickets/docket-nwi.23.md
- crates/docket-core/src/herdr.rs (Terminal::build, live_snapshot around line 700: only Turn::Building enters builds)
- crates/docket-core/src/slots (reading.rs lapse, pause.rs GrantLapsed, how a grant is matched to a start)
- docs/specs/build-slots.md (grant, start and lapse rules)
- AGENTS.md


## Tickets
docket-nwi.23

## Skills
- tdd
- verify-before-claiming


## Decisions already made
- Match a grant to its start by any live terminal labelled with the ticket, in any turn state (working, done, idle, blocked, error), excluding scratch and issue-chat terminals as today.
- Keep today's running count unless the spec says otherwise: whether an idle build counts against the running total is out of scope; say what the code does in the report.
- A grant with no live labelled terminal by its deadline still lapses and pauses as today.
- Tests: a fixture with a grant and a live done terminal before the deadline writes no lapse line and no pause; with no terminal it lapses and pauses; an issue-chat terminal with the label doesn't count.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.23 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-nwi.23 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.23 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/idlegrant. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
