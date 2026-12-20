# Brief: docket-p9m.19.1

## This build
- Ticket: docket-p9m.19.1
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-p9m.19.1 on feat/docket-p9m.19.1-collision-verdict
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): collverdict
- Base: 3abd2c9bd2920d79f2aa452cbf8727119356c74b
- Report: ~/dev/utils/docket/builds/docket-p9m.19.1/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-p9m.19.1: docket records, next to each grant, a collision verdict (clear, exact overlap, unknown footprint, unavailable roster) from declared Touches paths plus the observed footprints of builds in flight and open PRs, without changing who gets a slot.


## Read first
- `AGENTS.md`; `docket show docket-p9m.19.1` in `~/dev/utils/docket`; docs/specs/collision.md and collision.design.md (merged in #459); section A of builds/docket-p9m.19/report.md; the slot machine and capacity reader (docs/specs/build-slots.md).


## Tickets
docket-p9m.19.1

## Skills
- `tdd` with the acceptance list in the ticket.
- `principles` state-machine-skeleton: the verdict is pure and scored before rank.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Observation only: grants, rank, holds and tickets don't change. Prove it with a fixture whose actual grants stay identical.
- Nothing is fetched under the machine lock; use snapshots made outside it.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask. Gate: scripts/gate.sh. Write report.md with RED, GREEN and the gate and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.1 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.19.1 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.1 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-p9m.19.1. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
