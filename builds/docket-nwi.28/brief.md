# Brief: docket-nwi.28

## This build
- Ticket: docket-nwi.28
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-nwi.28 on feat/docket-nwi.28-p0-first
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): urgent
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-nwi.28/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-nwi.28: in the slot queue, a P0 ticket's job ranks ahead of every non-P0 job from any project, so it gets the next freed slot; and a design-labelled ticket whose Design is 'Specified: the owner described the look' queues as new work, not a design round.


## Read first
- `AGENTS.md`; `docket show docket-nwi.28` in `~/dev/utils/docket`.
- The slot machine's rank passes and how a job's type is chosen for a design-labelled ticket.
- docket-p9m.19.2 (PR #471, unmerged): it changes both rank passes to skip collision-blocked jobs. Read its report at `builds/docket-p9m.19.2/report.md` so your rule composes with it.


## Tickets
docket-nwi.28

## Skills
- `tdd` at the slot fixtures: a full queue where a new P0 job takes the next freed slot; a specified-design ticket queued as new work.
- `principles` (state-machine-skeleton: the rank rule lives in the slot machine's table or rank function, not beside it).
- `code-review`, `verify-before-claiming`.


## Decisions already made
- One ranking rule: P0 first, then today's order unchanged among the rest (and among several P0s). The slot count, holds and guarantees don't change. Prove non-P0 order is identical with a fixture comparison.
- Keep the change small and local to the rank function so it merges cleanly with #471; if #471's admission check must run before or after your rule, say which in the report (a collision-blocked P0 still waits).
- Report how a ticket becomes P0 today and who can set it. 'P0 stays owner-only' is a ticket risk; don't add enforcement here unless it's a one-line existing check, and say what would be needed.
- Nothing a user sees changes. The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.28 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-nwi.28 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.28 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.28. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
