# docket-c9s.6 Separate hint: round 3 report

Head `132308696b8f069d011de82723811db17445c2b6` on `feat/docket-c9s.6-queue-hint`. Not pushed. Earlier work and tests: `report-r2.md`.

## This round
1. **Scope.** The forecast now covers only `repo.new_tickets()`, the rows under "Needs your decision" (`crates/docket-cli/src/slots.rs`, one loop). It no longer covers every unapproved ticket. The CLI test gained `app-4`, kept in the Backlog, and asserts it gets no forecast. Same commit message trail: `perf(docket-c9s.6): ...`.
2. **Base.** Cached `origin/main` contains "Merge pull request #575" (`f0b9d14a`). Merged it with no conflicts. `go/view/context.rs` needed no resolution; c9s.7 still overlaps it, plus `input_tests/new_decisions/context.rs`.

## Cost
Measured with a throwaway ignored test, since removed, that copied `~/dev/utils/docket/tickets` (620 files, read-only) into a temp repo and ran the window's slot read. Debug build, `nice`, 3 slots. The times are the rank, then the forecast block, taken inside the read.

| Scenario | Rows forecast | Rank without forecast | Forecast added |
| --- | --- | --- | --- |
| Real tickets as they are | 0 candidates, 1 blocked | 0.3 ms | 0.01 ms |
| Every open ticket made a Backlog row, Go removed | 6 candidates, 5 blocked | 0.3 ms | 0.3–0.4 ms |
| Plus 200 synthetic Backlog rows | 206 | 0.3 ms | 7–9 ms |
| Plus 500 synthetic Backlog rows | 506 | 0.3 ms | 15–25 ms |

The whole window read on the first poll was about 350–500 ms in every scenario, and 40–100 ms on later polls. That is ticket loading, and it varies by about the same amount from run to run as the forecast adds. The real repo has only 2 deferred tickets, so the forecast adds well under 1 ms per poll here. Even 500 rows stay under the 100 ms line, so I propose no cap. Not stressed: a long wait history and machines with many running builds. The history is replayed once per read, but each row still pays for the rank, `rosters(history)` and `queue()`'s `ahead` lists. If the Backlog list ever shows thousands of rows, cap forecasts at the first 50 rows.

## Pictures
Before = merged main `f0b9d14a`, after = this head, rebuilt and recaptured (private headless Sway, made-up data, fixture home only). Crops are identical in size to round 2. All eight were checked. Layout unchanged: counts as today, muted `If approved now: slot available` / `#3 in line` / `still blocked` below them, approved rows unchanged.
Captured: f0b9d14a47ba9e59f39e7d67f58d98aa525ff9bc 132308696b8f069d011de82723811db17445c2b6
Files: `builds/docket-c9s.6/evidence/{slot-free-1198-dark,slot-free-658-light,would-wait-1198-dark,would-wait-658-light}/{before,after}.png`; manifest `evidence/manifest.json`.

## Verification
- `verify-slots` script: pass.
- Final gate, run once from the main checkout, passed at `13230869`:
  `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.6 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates feat/docket-c9s.6-queue-hint: ok`. That run also records the gate; I ran no second one. As before it ran as a background shell job, not a Herdr terminal.

## Review notes
- **Standards:** the instrumented timing lines and the measuring test are removed; `git diff` against the previous head shows only the loop change and the extra test row.
- **Spec:** the forecast follows the rows the owner sees. Tests from round 2 still hold: core ranker match and no-write, CLI no-journal, window hint shown on unapproved rows only.
- **Risk:** the forecast scope now relies on `new_tickets()` matching what the window lists. Both use that function. A ticket shown by another path, such as the ledger, gets no hint. Measurements are debug builds on one machine.
