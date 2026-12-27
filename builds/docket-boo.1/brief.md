# Brief: docket-boo.1

## This build
- Ticket: docket-boo.1
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.1-ticket-state on feat/docket-boo.1-ticket-state
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-boo.1-ticket-state
- Base: 4a4df6388cfc3f5d7df8e9b5819b324373fb0b4b
- Report: ~/dev/utils/docket/builds/docket-boo.1/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-boo.1: one place that decides every open ticket's state (state, reason, cause, start time), and a read-only command that lists every open ticket, for one project or all of them, with that state, its reason and how long it has been there.


## Read first
- `AGENTS.md`; `docket show docket-boo.1` and `docket show docket-boo` (the epic) in `~/dev/utils/docket`.
- The spec `docs/specs/home.md`: decisions 1 to 4, 6, 7 and 33; acceptance checks 7, 9 and 10. Rows 7 to 11 of the table in decision 3 belong to the next ticket (docket-boo.2), not this one.
- The design pack `docs/specs/home.design.md`: the state rules' pattern and its checked rules (the replay of 26 December and the cold-read cases).
- How views decide state today (Board, List, footer, `docket ready`, `go-state`), so you know what disagrees; read them, don't change them.


## Tickets
docket-boo.1

## Skills
- `tdd`: a pure function from a ticket's facts to (state, reason, cause, started_at), with a case table covering every row it owns and every pair of neighbouring rows that can both match. Follow the house state-machine rule (`docket_fsm` where the design pack's pattern is a machine).
- Clocks from saved records only (decision 6), tested with a test clock; no start time means no time and no Stuck by the clock.
- Herdr not answering: the last answer and its age, and nothing new becomes Stuck (check 7).
- Repeated runs change no slot record and send no notice (check 10): test it.
- `codebase-design` for where the deciding module lives; `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- The spec and design pack were approved in docket-q-db6e47c0565b684f; this breakdown in docket-q-0ef0f70a6ef8a409. Follow them; when they leave something open, ask with `hc send` rather than choosing.
- Read-only: the command writes nothing (no slot records, notices, holds or claims).
- No view changes in this ticket: what any view shows today stays the same.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Write files with the edit tool only. If a cargo build's sccache clients sit at zero CPU with no rustc child for 10 minutes, stop only your own command by PID and rerun it with `RUSTC_WRAPPER=` in its environment.
- Running siblings: docket-n0r.6, docket-n0r.7, docket-n0r.9 (settings and ticket rules), docket-n0r.15 (model defaults); merging: docket-q9m.2, docket-m0e, docket-n0r.13, docket-n0r.14.
- Name in the report any CLI/contract output a consumer must read, with its JSON shape.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The case table, clock, Herdr-silent and repeat-run tests above pass and were seen failing first.
- Time to open the Board for all projects today is measured with the installed docket, and saved (with the command and machine conditions) in the report as the baseline for check 9.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-boo.1 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the command's usage and JSON, the case table, a run against the real projects compared with a few tickets, the baseline, and `## Review notes`. Send `[docket-boo.1 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-boo.1 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-boo.1-ticket-state. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
