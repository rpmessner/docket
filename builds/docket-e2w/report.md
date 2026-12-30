# docket-e2w build report

Build commit `911f3263`. Branch tip `721f010e` includes `origin/main` at `17f01142`.

`docket connect end <ticket> --reason <text>` lets a live owner or coordinator end a run while Foreman is disconnected. It records who ended it, when and why, and drops its pending messages. It leaves the ticket, Go and any separate holds or questions alone. It does not stop workers.

**Try it:** With this build of `docket`, use a disposable ticket with an open Foreman run. Disconnect Foreman and confirm its workers stopped. From the ticket checkout in an owner or coordinator Herdr terminal, run `docket connect end <ticket> --reason 'Taking over by hand'`, then `docket slot ask <ticket> fix_round`. The ask is accepted; reconnecting Foreman neither replays the old run nor starts the ticket again on the same Go. I left the real `fm-i8x` and `docket-b0g` runs untouched.

**Verified on Rust 1.101.0:** Reproduced `already running` before the fix. All 24 connect tests passed on the merged branch, including the connected refusal, durable receipt, accepted fix-round ask and reconnect. `docket check` was valid. The gate stopped at Clippy; every reported lint also appears on clean `17f01142`. Ran every later step: no-desktop build, cargo-deny, lint floor, text guard and both script suites passed. Workspace tests had 2,807 passes and one failure, `input_tests::pull_buttons::owner_unfixable_picture_offers_send_back` (`saved.is_some()`); the focused rerun failed identically on the branch and clean `17f01142`. No UI changes or pictures.

Logs: `/tmp/docket-e2w.jkNKcn/main-17f01142/`.
