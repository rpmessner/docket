# docket-cfm report

Branch `fix/docket-cfm-load-flakes`, base b5ff0302. Commits: 63f05f84 (three fixes), 14c8c259 (sleep-holder wait, per coordinator's extra evidence), 3517c5aa (clippy). Final HEAD **3517c5aa**.

## Method
Load: 64 `yes` burners (killed by PID after each run) on a machine already at load 60-90. Each test run 20 times from its built test binary, `RUST_TEST_THREADS=3`. The slots test ran as its module (`slots::window::tests`) so sibling tests fork in parallel, as in the gate. Scripts: `/var/tmp/docket-cfm-load-flakes/loop.sh`.

## Diagnosis and fix per test
1. **`gate_locks::tests::live_orphaned_holder_is_resolved_via_proc_fd`**: fixed 100 ms and 150 ms sleeps. Under load `inspect` runs before the waiter flock blocks, or while the holder still shows as the `sh` that is forking `sleep` (the `contains("sleep 5")` failures in gate-fail-4). Fix: dropped the 100 ms sleep (the lock is held before the starter exits). Poll `inspect` until the holder command contains `sleep`, 20 s deadline. Holder sleep 5 → 30 so it outlives the poll. Not reproduced locally (0/20 before).
2. **`slots::window::tests::raising_the_limit_...`**: the window reader deliberately uses a zero lock wait and reports `Paused("another docket process held the slot lock too long")`. A sibling test's fork briefly holds the lock-file descriptor (fork-to-exec). This is intended product behaviour, since the next poll retries, so I did not change it. Fix: the test fixture's `read` polls until `Ranked` (60 s deadline), as the window does. All tests in that module share the helper. `read` now takes `&[String]`.
3. **`input_tests::mermaid::the_design_pack_...`**: two causes. (a) The drawing runs on a background thread and the test drew once; it now redraws until the diagram is visible (30 s). (b) After that fix it still failed 1/20: the product's 2 s `DEADLINE` in `mermaid/native.rs` expires in a debug build under load, the fence ends "Drawing stopped" and never appears. **Product timeout left at 2 s**; under `cfg!(test)` it is 60 s. This touches a product file but not product behaviour. Flagging it since the brief said to ask on product timeouts. Say so if you'd rather handle it differently.

Not changed: the sibling `gate.sh without flock` test in gate_locks.rs has the same 150 ms sleep. It's outside the three named tests.

## Failure rates under load (failed/20)
| test | before | after |
|---|---|---|
| gate_locks orphaned holder | 0/20 (0/20 at lighter load) | 0/20 ×5 runs (0/100) |
| slots raising_the_limit (module run) | 1/20 | 0/20 ×5 runs (0/100) |
| mermaid design pack | 3/20 | 1/20 after the poll alone; 0/20 ×5 runs (0/100) after the test-deadline change |

Last full loop at HEAD 3517c5aa: 0/20, 0/20, 0/20.

## Review (own pass; standards, spec)
- Standards: found two clippy errors in my first version (arithmetic on `Instant`, wildcard match arm) and a needless-pass-by-value; fixed in 3517c5aa. Clippy clean with warnings denied on the three crates. `cargo fmt --check` clean.
- Spec: only tests changed, plus the `cfg!(test)` constant. No persistence, wire or API changes, so no Risk axis.

## Gates
- `closeout.py gate docket-cfm --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` at 3517c5aa: `gates fix/docket-cfm-load-flakes: ok` (earlier run at 14c8c259 failed only on clippy, fixed). Slot wait was ~43 min.
- Listed gates at 3517c5aa, all ok:
  - `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-platform --lib gate_locks`
  - `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --bin docket slots::window`
  - `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-window --lib mermaid`

## Cleanup
Burners stopped. My gate terminals t897 (killed on purpose), t89x and t8cx have exited. No other terminals started. Nothing under `/var/tmp/docket-cfm-load-flakes` is in the worktree.
