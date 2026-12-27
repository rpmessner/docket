# Brief: docket-nwi.64

## This build
- Ticket: docket-nwi.64
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.64-report-window on feat/docket-nwi.64-report-window
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.64-report-window
- Base: 0d061683ebaf2460c65cac62e08e16584f37658c
- Report: ~/dev/utils/docket/builds/docket-nwi.64/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-nwi.64: `docket capacity report` can answer "how did last week go" by itself. Add a time window (start and an exclusive end) and a per-project rollup that pools samples before computing percentiles, keeping the state carried in from before the window.


## This round
Publishing conflicted with main at 3b2a074c, which now has #634 (docket-boo.1, the shared ticket state). Conflicts:
- `crates/docket-core/src/slots/history.rs`
- `crates/docket-core/src/slots/history/summary.rs`

Merge `origin/main` (3b2a074c) into your branch locally (`git merge origin/main` in this worktree; no fetch or push). Resolve by keeping both sides: boo.1's additions and your window and project rollup. Change nothing else. Rerun the report tests and the live-week comparison (the 24 kind rows and five project rows must still match), then run the recorded final gate from your brief. Write `report-r2.md` with the conflicts and how you resolved each one, and send `[docket-nwi.64 report] PATH`.

## Read first
- `AGENTS.md`; `docket show docket-nwi.64` and `docket show docket-nwi` in `~/dev/utils/docket`.
- docket-nwi.22's note `notes/2026-12-27-check-build-slots-live-week.md` in its worktree (`~/dev/utils/docket-worktrees/`, branch `docs/docket-nwi.22-live-week`; not merged yet). Its projection script defines the expected behaviour: carry-in kept, samples ending outside the window excluded, cutoff exclusive, job kinds pooled for project totals, first start only for the first-start figure.
- The current `docket capacity report` (D13, from docket-nwi.21) and its tests; spec `docs/specs/build-slots.md`.


## Tickets
docket-nwi.64

## Skills
- `tdd` at the report's pure function: a fixture history with waits crossing both window edges, several job kinds and two projects. Its figures must equal what the nwi.22 projection script gives on the same fixture. Test the default too: no window means the whole log, exactly as today.
- `codebase-design` if the report needs a new seam; `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Read-only command: it writes nothing.
- Existing output stays the same when the new flags are absent; add fields rather than renaming them. Name every new JSON field and its shape in the report.
- Percentiles use the same method the report uses today.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Write files with the edit tool only. If a cargo build's sccache clients sit at zero CPU with no rustc child for 10 minutes, stop only your own command by PID and rerun it with `RUSTC_WRAPPER=` in its environment.
- Running siblings: docket-nwi.63 (slot-wait analysis, read-only), docket-geg (zbus advisory, lock file and deny.toml), docket-n0r.16, docket-n0r.8 (design round), docket-n0r.7 and docket-n0r.9 (merge rounds).


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- The fixture and default-behaviour tests pass and were seen failing first.
- A run against the real history for 2026-12-20 16:01:42Z to 2026-12-27 16:01:42Z reproduces docket-nwi.22's project figures.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.64 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. It may fail only on cargo-deny RUSTSEC-2026-0724 until docket-geg merges; if so, say so in the report.
- Report with the command's usage and JSON, the comparison with nwi.22's figures, and `## Review notes`. Send `[docket-nwi.64 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.64 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.64-report-window. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
