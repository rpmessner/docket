# Brief: docket-nwi.68

## This build
- Ticket: docket-nwi.68
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.68-design-grants on fix/docket-nwi.68-design-grants
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.68-design-grants
- Base: 5147a8d6492cb21d91028c12e933b669b0d3845c
- Report: ~/dev/utils/docket/builds/docket-nwi.68/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-nwi.68: a ticket whose design round is prepared gets a `design_round` grant, never `new`. Today docket can issue a build grant that the launcher refuses, so the slot runs out unused.


## Read first
- `AGENTS.md`; `docket show docket-nwi.68` and `docket show docket-nwi` in `~/dev/utils/docket`.
- docket-nwi.66's note on grant lapses (case 3): `notes/` on main, or the `research/docket-nwi.66-grant-lapses` branch if it isn't merged yet.
- The slot ranker and grant code in docket-core (how a ticket's job kind is chosen, and how `docket ready` decides `needs_design`); spec `docs/specs/build-slots.md`.
- Skills side, for the contract only: `~/dev/utils/skills/skills/dispatch/scripts/launch.py` (which grant kind a prepared design round redeems), and skills sk-xr6.123's regression tests.


## Tickets
docket-nwi.68

## Skills
- `tdd`: a fixture where a ticket's design round is prepared and still waiting for pictures, so `docket ready` shows `needs_design`. The grant kind must be `design_round`. This test fails first.
- A ticket with an approved pick still gets `after_pick`, and a plain build still gets `new`.
- A replay of the docket-nwi.66 case 3 history shows the corrected kind, if the note's evidence lets you build it.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- docket decides the kind; skills never asks for `design_round`.
- Only the kind changes; ranking, holds and the size of the line stay as they are.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Create new files with the write tool, then change them with the edit tool. If a cargo build's sccache clients sit at zero CPU with no rustc child for 10 minutes, stop only your own command by PID and rerun it with `RUSTC_WRAPPER=` in its environment.
- Running siblings: docket-nwi.67 (slot history notices; waiting to rebase on #640), docket-n0r.18, docket-euh.1 (design), docket-boo.2 (publishing; reads the slot order). If you touch the same slot files as nwi.67, say so in the report.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The tests above pass and were seen failing first.
- Final gates, recorded from the main checkout, in this order:
  `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.68 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' --gate 'timeout 900 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash .agents/skills/verify-slots/verify-slots.sh'`
- Report with `## Review notes`. Send `[docket-nwi.68 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.68 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.68-design-grants. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
