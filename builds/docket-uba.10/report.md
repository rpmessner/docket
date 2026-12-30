# docket-uba.10 build report

Branch `feat/docket-uba.10-foreman-answers`, head `ae270c58`. The first recorded conversations are in `024e1dcc`; the branch also records automatic send-back and a written Design answer. Wire version stays 2.

- Set Aside and owner/automatic Send Back return `unanswered`. Send Back includes the rejected head, the reason and any owner comment. Tests kill `docket connect` before delivery or acknowledgment, compare the replayed frame, and check that acknowledging it clears the wait without authorizing merge. A fix can ask again at a new head.
- A current written owner answer can clear the pull-time Design check without pictures when there is no pictured proposal. Reopening the question restores the gate. The tests confirm the text is not a pull approval.
- Foreman-routed work no longer sends coordinator slot, answer, approval or send-back notices. Scratch tests use real Docket processes and window input with a recording Herdr coordinator and a Foreman protocol peer. No installed Foreman worker or live board was used. Coordinator-route notices remain covered by the existing tests.

To replay, run `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-cli --no-default-features --locked --test connect` from the worktree (31 passed). Full suites passed for `docket-core` (737), headless `docket-cli` (667), `docket-window` (1,146), and `docket-wire` (6). Workspace/all-target Clippy with `-D warnings`, format check and `docket check` passed; `docket check` reported existing ticket warnings. The full release gate was left to the coordinator.

Integration: a dry merge with `feat/docket-uba.7-board-only` reports a conflict in `crates/docket-cli/src/connect/actions.rs`. When combining the branches, port the three new connect cases from the legacy Go fixture to the board-only `schedule_card` helper and rerun `--test connect`.
