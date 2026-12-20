# Brief: docket-nwi.19

## This build
- Ticket: docket-nwi.19
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/projorder2 on feat/docket-nwi.19-project-order
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): projorder2
- Base: 7a8bc2ed66e4879d6cd71d016e8c9fdc9365f30e
- Report: ~/dev/utils/docket/builds/docket-nwi.19/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-nwi.19's project order control in the project menu as the owner picked: Arrow pair.


## Read first
- `AGENTS.md`; `docket show docket-nwi.19` and `builds/docket-nwi.19/report.md` (the Arrow pair pictures and states) in `~/dev/utils/docket`.
- Throwaway prototype commit 32969fba on the old design branch, for reference only.


## Tickets
docket-nwi.19

## Skills
- `tdd`: pin each pictured state in a rendered window test before changing it.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner picked Arrow pair on docket-q-155c859e972e2cb1. Match its four pictured states: numbered, first-last (end arrows disabled), unlisted (no place number, after the numbered ones), error (save failure under the row).
- Place sits left of the project name; the arrows sit beside Park and Pin. Each arrow has an accessible name (Move up / Move down).
- Order is written through the existing project order setting from docket-nwi.10; no new store.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-nwi.19 docket-q-155c859e972e2cb1 4cdce946de55309c6dc9cb8be33c6ac737d69845b244f966e42ff43991d5f062 Arrow pair


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.19 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-nwi.19 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.19 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/projorder2. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
