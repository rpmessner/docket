# Brief: docket-4a0

## This build
- Ticket: docket-4a0
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-4a0-gate-lanes on fix/docket-4a0-gate-lanes
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-4a0-gate-lanes
- Base: 02e88714d4faddf3f32f05234f6a55849075099d
- Report: ~/dev/utils/docket/builds/docket-4a0/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-4a0: open gate lanes 2 and 3 from real processor use, not the load average, so up to three gates run while the machine has room and only one runs when it's really full.


## This round
Review finding: on your own replay, the new rule never opens a third lane and opens a second on only 14 of 60 readings. The ticket's check says that with several gates waiting and a game open, two or three run at once. Today that mostly stays at one.

The likely cause is the five idle cores each extra lane needs. A gate runs with `CARGO_BUILD_JOBS=3` and `RUST_TEST_THREADS=3`, so it uses about three cores at once.
- Base the per-lane reserve on what a gate actually uses: those job caps, or the gate receipts' CPU use if you can measure it. Explain the number you choose.
- Keep the other rules: nice time counts as taken, memory pressure stays shut, a just-opened lane reserves its room, lane 1 always works, FIFO, and the old rule where there's no `/proc`.
- Rerun the replay on the same samples, and give old and new allowances side by side, plus how many readings would open 2 and 3 lanes.
- If the replay shows three lanes would have pushed the machine near full, cap at two in those readings and say so.

Update the tests for the new reserve. Rerun the final gate from your brief, unchanged. Report as report-r2.md and send `[docket-4a0 report] PATH`.

## Read first
- `AGENTS.md`; `docket show docket-4a0` in `~/dev/utils/docket` (its checklist is the acceptance list, and Details has the 2026-12-27 measurements).
- `scripts/gate_slot.py` (the `usable` rule, lane admission and queue order) and its tests under `scripts/`.
- Gate receipts (`builds/*/gates.json`) for real wait and run times.


## Tickets
docket-4a0

## Skills
- `tdd` on the admission decision as a pure function over samples: high load average with idle cores opens lanes; low-priority (nice) gate work counts as taken; memory pressure keeps lanes shut; a just-opened lane counts before the next opens; lane 1 always works; order of arrival is kept; without `/proc` the old rule applies. Reproduce first: the old rule keeps lanes shut on a high-load, idle-core sample.
- Read `/proc/stat` deltas over a short window, and memory pressure from `/proc/pressure/memory` (fall back to `MemAvailable` if PSI is absent). Fixture files in the tests; no sleeping on the live machine in unit tests.
- `diagnosing-bugs` for the reproduction; `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Gates keep running at the lowest priority (`nice -n 19`).
- At most three lanes, as today.
- Python script change only; no docket CLI change.


## Scope and boundaries
- Stay in this worktree and branch; never push. Temp files under `/var/tmp`. Create new files with the write tool, then change them with the edit tool.
- Don't change the live gate lanes while testing. Other builds' gates are using them now. Measure the live machine read-only: sample `/proc/stat` and the queue state, and run the new decision over those samples beside the old one.
- Running siblings with gates in the queue: docket-z06, docket-n0r.7, docket-n0r.9, plus publishes. Stop only processes you started, by PID.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- The tests above pass and were seen failing first.
- Before and after over one busy hour: replay recorded samples (or sample live, read-only, for an hour) and report how many lanes the old rule and the new rule would have opened, minute by minute in summary.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-4a0 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with `## Review notes`. Send `[docket-4a0 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-4a0 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-4a0-gate-lanes. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
