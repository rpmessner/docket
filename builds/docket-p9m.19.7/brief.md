# Brief: docket-p9m.19.7

## This build
- Ticket: docket-p9m.19.7
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-p9m.19.7 on feat/docket-p9m.19.7-launch-join
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): launchjoin
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-p9m.19.7/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-p9m.19.7: record a join from each verified ticket launch to its pull request's publication and later head and target moves (canonical PR, head and base SHAs, timestamps, whether the objects are local), so the collision report can check predicted waits against real trial merges.


## Read first
- `AGENTS.md`; `docket show docket-p9m.19.7` in `~/dev/utils/docket`.
- `builds/docket-p9m.19.4/report.md` (why the dry run's three pairs couldn't be checked) and the collision report code from docket-p9m.19.4 (PR 470, not merged yet: read it from `origin/feat/docket-p9m.19.4-*` if your cached refs have it; otherwise from the main checkout's builds/docket-p9m.19.4/).
- Where launches are recorded (stage log, loop records) and where publication is recorded (closeout publish, pull records).


## Tickets
docket-p9m.19.7

## Skills
- `tdd` at the report seam: the ticket's two fixtures first (published then moved head gives a joined record and a trial merge; never published is reported as such, not as a miss).
- `codebase-design` for where the join lives (it reads existing records; it doesn't add a second source of truth for pulls).
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Leave grants, rank and merge policy alone. The join is derived from records docket already keeps plus what it must newly record at publish and head-move time; say which in the report.
- If you need the p9m.19.4 report code and it isn't on your base, stop and ask me rather than copying it.
- Nothing a user sees changes. The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.7 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.19.7 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.7 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-p9m.19.7. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
