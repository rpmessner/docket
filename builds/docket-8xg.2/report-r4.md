# Do first: recapture after #662

Merged `origin/main` into `feat/docket-8xg.2-do-first`. The merge needed no conflict fixes or changes to First. Fetched again before replacing the evidence; `origin/main` still matched the captured base. Nothing pushed.

Captured: 22a8f94699955e7e2b6e656d145fe9932444d2e9 480538ffe946e3da8e55cbed1ee8d6c3e3a2cecb

Recaptured all [six pairs](evidence/manifest.json) under their existing names. Both binaries came from `cargo build -p docket-cli --locked` in the normal dev profile. Both ran in the same private 1600 × 900 Sway session with the previous light theme, Visitor Kiosk and Field Guide fixtures, and isolated Herdr and forge stubs. No scratch window remains open.

| Pair | Compared with the previous capture |
| --- | --- |
| Do first | Before: only the board’s animated **Building (0)** spinner changed phase. After: pixel-identical. |
| Lane order | Before and after: only the spinner phase changed. |
| Reorder feedback | Before and after: only the spinner phase changed. |
| Not first | Before and after: only the spinner phase changed. |
| Approval | Before and after: only the spinner phase changed. |
| Pause | Before and after: only the spinner phase changed. |

The changed pixels are all within a 12 × 12 region at the spinner. Neither #662’s row menus nor the First controls changed these views. The capture also checked keyboard focus return, Undo for moves and removal, approval staying undecided, save retry, and Undo after resuming a paused ticket.

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on rerun, including the shared-kit text guard. The first run timed out in `one_start_and_one_owner_answer_survive_restarts_and_release_the_slot`; that test passed on rerun without a code change. `docket check` reported no errors. The build worktree is clean.
