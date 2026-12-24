# Brief: docket-nwi.57

## This build
- Ticket: docket-nwi.57
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.57-history-read on fix/docket-nwi.57-history-read
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.57-history-read
- Base: f0b9d14a47ba9e59f39e7d67f58d98aa525ff9bc
- Report: ~/dev/utils/docket/builds/docket-nwi.57/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Fix docket-nwi.57: every docket command line read parses the whole slot history (`~/.local/share/docket/wait-history.jsonl`, 660 MB, 227k lines), costing up to 9 s of CPU and 2.2 GB each, which freezes the desktop. Ticket: `docket show docket-nwi.57` (measurements and checks are there).


## Read first
- `AGENTS.md`; `docket show docket-nwi.57`.
- `crates/docket-core/src/slots/history.rs` (`History::read`, and `Cursor`, which the window already uses to read only new lines), the slot lifecycle and replay in `crates/docket-core/src/slots/`, and the verify-slots skill (`.agents/skills/verify-slots/`).
- Never read or copy the live history in place for tests: work on a copy in a temp folder.


## Tickets
docket-nwi.57

## Skills
- `diagnosing-bugs` first: measure, on a copy of the live file, what dominates (parse, line size, replay) and why each line is about 3 KB. Put the numbers in the report.
- Then `tdd` at the history read: a test that a summarised or incremental read gives the same replay result (grants, waits, order) as the full read, and that two writers at once lose no lines.
- `verify-slots` (required: grants come from this file) and `verify-before-claiming`.


## Decisions already made
- Slot decisions and their order must not change, and the history the slot week needs (to 2026-12-27, docket-nwi.22) stays readable.
- Never delete old lines without keeping a copy. Prefer reading less (a snapshot or checkpoint plus the tail, or a cursor persisted for command line reads) and writing smaller lines over pruning; if you propose pruning or compaction, stop and tell me before doing it.
- The window's existing incremental read keeps working.


## Scope and boundaries
In: how command line reads load the history, line size, tests, and a measurement on a copy. Out: slot rules.
Running siblings: docket-c9s.6 (slot forecast in `crates/docket-core/src/slots/reading/`, publishing), docket-c9s.7 and docket-xg4.49 (window). Keep edits in `slots/reading*` small and say which lines you touched.
Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`; the machine is the one freezing, so keep test runs narrow until the final gate. `git fetch` can fail from builds; use cached `origin/main`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- On a copy of the live file, `docket capacity --json` and `docket ready --go --json` each finish in under 1 second and under 200 MB, and print the same output as the installed docket on that copy (diff them).
- verify-slots passes, including its seeded checks if you changed replay.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.57 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report in the `pr` format with before and after numbers and `## Review notes`. Send `[docket-nwi.57 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.57 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.57-history-read. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
