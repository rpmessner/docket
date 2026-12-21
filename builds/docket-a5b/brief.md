# Brief: docket-a5b

## This build
- Ticket: docket-a5b
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-a5b on fix/docket-a5b-load-flakes
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): flakyload
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-a5b/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-a5b: make `pulls::images::tests::sixteen_pictures` and `input_tests::list_header::list_header_shows_quiet_legend_and_inline_search_hints` stop failing under load, while each still fails when its behavior breaks.


## Read first
- `AGENTS.md`; `docket show docket-a5b` in `~/dev/utils/docket` (the 2026-12-20 failures).
- The two tests and the code they exercise: the PR images loader and the List header input recording.


## Tickets
docket-a5b

## Skills
- `diagnosing-bugs`: reproduce each failure under load first (run the test while another `nice -n 19 cargo test -p docket-window` runs alongside), and record what made it fail.
- `tdd`: show each fixed test still fails against a deliberately broken version (serial loading; missing hint), then restore.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Tests only; no product change. The pictures test proves concurrency without a wall-clock bound load can break (for example, by observing overlap of in-flight loads with a controllable fake). The List header test must not depend on which input record is last.
- Done means 20 passes in a row of each under parallel load, plus the broken-behavior failures, recorded in the report.
- Nothing a user sees changes. The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-a5b --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-a5b report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-a5b --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-a5b. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
