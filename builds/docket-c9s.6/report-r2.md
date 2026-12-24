# docket-c9s.6 Separate hint: report

Head `6468f9c6a74cb153f0a6850eb0f15c3045d1a664` on `feat/docket-c9s.6-queue-hint` (base `b0731817`). Not pushed.

## What changed
On an unapproved ticket's Work approvals row, the Queue counts stay and a muted line below says `If approved now: slot available`, `#N in line` or `still blocked`. An approved ticket keeps its real place and gets no hint.

- `crates/docket-core/src/slots/reading/forecast.rs` (new): `forecast()` runs the real ranker (`read_prepared`, the body of `read_with_collisions`) once per candidate with a hypothetical approval at `seen.now`, against the same history and snapshot. It returns `Forecast::{Starts, Place(n), Blocked}`. History is replayed once and cloned per row; nothing is appended or granted. A refused hypothesis gets no forecast.
- `reading.rs`: split `read_with_collisions` into it plus `read_prepared`; `Reading.forecast`.
- `graph.rs`/`repository.rs`: `unapproved_state` reads a Backlog ticket as Ready once approved. Without it every Backlog ticket read as blocked, which the first capture showed.
- `inputs.rs`: `job_at`, so a job can be built without Go.
- `docket-cli/src/slots.rs`: `RankInput` collects approvable and blocked unapproved tickets; the window read fills `forecast`, coordinator reads never do. The per-ticket `match` became `classify()` with the same behaviour. Go'd tickets still go through it.
- `docket-window`: `context.rs` renders the hint as the Queue fact's muted detail line. `SlotReading::Ranked` now holds `Box<Reading>` because the new field tipped clippy's `large_enum_variant`.

## Tests
Red then green, shown by mutating the forecast to always return `Blocked`:
- Core, `crates/docket-core/tests/forecast.rs`: `a_free_slot_forecasts_that_it_starts_at_once`, `a_busy_machine_forecasts_the_place_the_ranker_gives` (red), `a_ticket_the_ranker_cannot_admit_stays_blocked`, `an_already_approved_ticket_has_no_forecast`, `forecasting_reserves_nothing_and_leaves_the_real_read_unchanged` (red). Each compares with the place the real ranker gives once the ticket is approved.
- CLI: `slots::window::tests::window_read_forecasts_an_approval_without_logging_or_granting_it` (Backlog ticket → `Place(1)`, its dependent → `Blocked`, no lines, no waiting entry, history unchanged).
- Window: `queue_hint_sits_muted_under_the_counts_of_unapproved_rows_only` (red with the hint disabled; 658 and 1198; absent on approved rows and without a forecast).
- `verify-slots` script: pass (exit 0, three lock tests ok). The seeded mutation checks were not run; the rank is unchanged, only reused.

## Pictures
Names as designed; before = main `b0731817`, after = head. Private headless Sway, made-up data, config only in the fixture home. Manifest: `builds/docket-c9s.6/evidence/manifest.json`.
Captured: b0731817059d58c9b8c74145e63ee9b9914a483e 6468f9c6a74cb153f0a6850eb0f15c3045d1a664
(The pictures were taken from the binary at `67407578`; later commits are a clippy fix, boxing and test writes, with no rendering change.)
- slot-free-1198-dark, slot-free-658-light: `evidence/<name>/{before,after}.png`
- would-wait-1198-dark, would-wait-658-light: unapproved row stacked over the approved `#2 in line` row.

All eight crops were inspected. Muted 12 px line under the counts, `If approved now: #3 in line` / `slot available`; the approved row unchanged. The epic row has no hint (epics aren't forecast). An unapproved ticket waiting on a dependency reads `still blocked`.

## Review notes
- **Standards:** disallowed `Result::ok` and `fs::write`, and `unwrap` outside a test module, were flagged by clippy and fixed. Fmt, clippy and deny are in the gate.
- **Spec:** every done criterion is covered. Nothing writes. Forecast is window-read only, and the poll's reuse path keeps it with the cached reading.
- **Risk:** a forecast costs one rank per eligible unapproved ticket per un-reused poll. The replay is shared, but `collision::rosters(history)`, `queue()`'s quadratic `ahead` lists and the rank itself repeat per row. Not measured. Reuse covers unchanged polls; a cap or a row-only projection is the follow-up if it shows. The forecast uses the ticket's own Go clock at `now`, so an epic-inherited Go would rank differently. Hypothetical specified-design handling shares the global `specified` set (only consulted per id).
- Overlap with c9s.7 (Origin lines): `go/view/context.rs` (`render`, the `queue` fact), and `input_tests/new_decisions/context.rs`.
- Unverified: a real-Herdr run; forecasts for epics or tickets that can't join (omitted by design).
- Process note: the gate ran as a background shell job, not a Herdr terminal.

## Gate
`cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.6 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates feat/docket-c9s.6-queue-hint: ok`, at `6468f9c6`. It is the recording run; I did not run a second one.
