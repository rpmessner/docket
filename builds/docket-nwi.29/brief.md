# Brief: docket-nwi.29

## This build
- Ticket: docket-nwi.29
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-nwi.29 on fix/docket-nwi.29-closed-parent-go
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): orphango
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-nwi.29/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-nwi.29: open children of a closed parent keep the Go they had through it and stay in `docket ready --go` with their pickup, and `docket check` warns about open children under a closed non-epic parent.


## Read first
- `AGENTS.md`; `docket show docket-nwi.29` in `~/dev/utils/docket`.
- How Go is inherited (the `go_from` field) and how `ready --go` and the slot queue read eligibility.


## Tickets
docket-nwi.29

## Skills
- `tdd` at the CLI seam: the ticket's fixture (epic → task with inherited Go → closed task with two open children) first.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Choose between 'inherit from the nearest open ancestor' and 'keep the Go the closed parent gave' and say why in the report. Whichever you pick, a closed parent must never grant Go it didn't have while open, and an explicit Go, Backlog or hold on the ticket itself wins as today.
- The queue and `ready --go` must agree; prove both read the same rule.
- Nothing a user sees changes in the window. The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.29 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-nwi.29 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.29 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.29. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
