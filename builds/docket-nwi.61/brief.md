# Brief: docket-nwi.61

## This build
- Ticket: docket-nwi.61
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.61-dead-agent on fix/docket-nwi.61-dead-agent
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.61-dead-agent
- Base: d44c67202d60fee5dc895f059992eed7f761973c
- Report: ~/dev/utils/docket/builds/docket-nwi.61/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
A build whose agent has died stops counting as running. Docket lists it as stalled, with the reason, so the coordinator recovers it. Builds that run as a plain program and never report an agent status still count as running, and a build that has only just started is not called dead.


## Read first
- `AGENTS.md`; `docket show docket-nwi.61` and `docket show docket-aig` (rethinks "stalled") in `~/dev/utils/docket`.
- `Terminal::build`, `Terminal::foreground_agent` and `recoverable_shell` in `crates/docket-core/src/herdr.rs`. Every reader of that build state: the running count, slot count (`crates/docket-core/src/slots/`), Building column and stalled list.
- Skills `dispatch/go-queue.md` → Slots, and docket's slot rules in `docs/` for when a slot is given back.


## Tickets
docket-nwi.61

## Skills
- `tdd` at `Terminal::build`: red tests for a build terminal restored as a bare shell (no agent status, shell in the foreground) reading as stalled with a reason; a plain long-running program with no status still reading as building; a just-started build with no status yet still reading as building.
- A slot test: a dead build stops counting toward the running total, per the rule you choose below.
- `diagnosing-bugs` if the cause isn't where the ticket says. `verify-before-claiming` before the report.


## Decisions already made
- When docket cannot tell, it keeps today's reading (building). A wrong "dead" lets more builds run than the limit allows.
- Docket only reports: it never retires, restarts or closes terminals.
- On whether a dead build gives its slot back at once or only after the coordinator confirms: pick the option the slot rules and verify-slots model support, keep a build whose agent ended while the coordinator runs its publish counted (one of the three in the incident), and explain the choice in the report. If neither fits without changing grant rules, stop and ask the coordinator.


## Scope and boundaries
In: `crates/docket-core/src/herdr.rs`, the slot reader in `crates/docket-core/src/slots/`, the stalled list and running count where they read that state, their tests and the verify-slots model if the slot rule changes.
Out: the window's look, skills repo scripts, retire/restart behavior.
Running sibling: docket-ism design round (window top bar, throwaway branch), if it gets its slot. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The red tests above pass, and the full verifier passes: `env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-slots/verify-slots.sh`.
- Final gates, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.61 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-slots/verify-slots.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the red and green test names, the slot rule chosen and why, the fix in one paragraph, and `## Review notes`. Send `[docket-nwi.61 report] PATH` to the coordinator. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.61 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.61-dead-agent. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
