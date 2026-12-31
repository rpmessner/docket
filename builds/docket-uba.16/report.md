# docket-uba.16 — Graph and layout tests

Port commit `e7d71eef3`; verified branch head `b4e401343` includes the lint follow-up and merges board tip `d96884098`. The port changes six assigned input-test modules only. `graph_factory`, `graph_unblocks` and `scroll_cue` already passed and are unchanged. No push, install, ticket status change or production code change.

- Graph tests now seed saved Ready, In progress, Review and Blocked cards. They still check camera fit and history, Backlog counts, stage-log reload, tooltip keyboard access and off-graph counts.
- The offscreen reveal fixture opens the Board’s Done column. The scroll-padding test measures clearance from the fixed Chat action and still checks both document paths and the inbox.
- Local and foreign dependency tests show a failed build is Stuck without a saved wait, even if the dependency has an open Step. Saving the exact dependency wait clears Stuck without scheduling the Backlog blocker.

No tests deleted. Replaced assertions for the Graph “Needs your approval” mark and legend, the old Home Finished-epic view and the reader’s retired approval-action footer. The old Go projection’s inference from an unscheduled dependency was replaced by the explicit saved wait, as agreed with the coordinator.

## Verification

At `4ee3630fd`, the focused baseline had 16 passes and 11 failures. Opting into `reveal_bounds::evidence_shots` separately reproduced a missing narrow `Tickets` target. At `b4e401343`, all **27 tests passed** across the nine assigned modules, with both reveal and scroll-padding captures enabled. The capture rerun uses a fresh output directory: reveal captures intentionally refuse to overwrite a PNG. Scoped `cargo clippy -p docket-window --tests --locked -- -D warnings`, `cargo fmt --all --check`, `git diff --check`, and installed `docket check --json` passed; docket reported existing ticket advisories, no errors. No full window suite or workspace gate was run. All test renders were headless; no scratch window or branch `docket` process was used.

To try: in the build worktree, use a private target and private XDG homes, and run `nice -n 19 cargo test --locked -p docket-window --lib -- input_tests::graph_fit:: input_tests::stalled_asks:: --test-threads=1` with `CARGO_BUILD_JOBS=4`. Expect five passes. Logs and sample PNGs are in `/var/tmp/docket-uba.16.L0YFWV/` (`baseline.log`, `reveal-red.log`, `final-r3.log`, `clippy-r2.log`, `reveal-final-r3/`, `scroll-final-r3/`). The sample narrow Board still shows the unrelated “Pull details unavailable” badge and truncates the In progress heading when Done is expanded. Nothing to try in the installed app.
