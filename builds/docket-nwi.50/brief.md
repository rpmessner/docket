# Brief: docket-nwi.50

## This build
- Ticket: docket-nwi.50
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.50-gate-admission-fd on feat/docket-nwi.50-gate-admission-fd
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.50-gate-admission-fd
- Base: 679b574191c8939b34a607dca786712578865c73
- Report: ~/dev/utils/docket/builds/docket-nwi.50/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
`scripts/gate_slot.py` tells its caller when it starts waiting for a machine slot and when it gets one, over an inherited file descriptor. Dispatch's `closeout.py` (skills sk-xr6.82) can then start a gate's time limit only once the gate is admitted, so a gate stuck in the queue no longer times out without running. Ticket: docket-nwi.50 (`docket show docket-nwi.50`).


## Read first
- `docket show docket-nwi.50`: the wire shape there is agreed with the skills build. Don't change it.
- `scripts/gate_slot.py` and `scripts/test_gate_slot.py` as merged in #529 (docket-nwi.38, FIFO admission).
- `docs/coordinator.md` is the coordinator's; don't edit it.


## Tickets
docket-nwi.50

## Skills
- `tdd`, at the subprocess seam. Run `gate_slot.py` as a child with `HOUSE_GATE_ADMISSION_FD` set to a pipe's write end, then read the pipe. It shows `waiting`, then `progress <line>` while queued, then `acquired` before the check's first output.
- Tests that pin: the check subprocess doesn't inherit the fd; without the variable, stdout and stderr are byte-identical to today's; a closed reader doesn't fail the gate (it falls back to stderr).
- `verify-before-claiming` before the report.


## Decisions already made
- Wire shape (from the ticket). With `HOUSE_GATE_ADMISSION_FD` (a decimal inherited fd) set:
  - write `waiting\n` just before acquiring;
  - send each queue message as `progress <line>\n` instead of to stderr;
  - write `acquired\n` once the lock is held and before spawning the check.
- Flush every line. The fd is not passed to the check.
- A failed write never stops the gate: fall back to stderr.
- Without the variable, today's behaviour is unchanged.
- These are protected files, and this pull request is where the owner approves them. If a hook refuses an edit to `scripts/`, stop and send t5cg the refusal text, including any fingerprint it prints. Don't work around it.


## Scope and boundaries
In: `scripts/gate_slot.py`, `scripts/test_gate_slot.py`.
Out: admission order, slot count, load threshold, exit codes, `scripts/gate.sh`, anything in the skills repo.
Running siblings: the after-pick builds of docket-xg4.39, docket-gi0 and docket-xg4.43 (all in `crates/docket-window`, no overlap). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The tests above fail before the change and pass after: `python3 -m unittest scripts/test_gate_slot.py` (or the repo's existing runner for it).
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.50 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. A timeout spent entirely in the gate queue is not a failure: rerun it.
- Report with the exact wire shape as built (one line per message), the red and green test names, and `## Review notes`. Send `[docket-nwi.50 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.50 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.50-gate-admission-fd. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
