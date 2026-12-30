# docket-4u1 report

**Changed:** `crates/docket-window/src/input_tests/pull_buttons.rs` now runs this click/persistence test in the existing isolated-home runner and scrolls the send target into view before clicking. The test remains at 1000×900 and still reads the persisted record. No Send back behavior changed.

**Root cause:** the button could be below the visible pull-pane area at 1000×900; the footer began at y=851 while the button was at y=839.5–867.5. The pane is scrollable, so the test now uses its existing `reveal_work_target` helper before clicking. The old test also read ambient `XDG_DATA_HOME`: the owner data folder contained a matching record for this exact fixture pull/head, which could make the assertion pass without the click. The isolated runner gives the test its own empty data home. A negative control with the click removed failed at `assert!(saved.is_some())`.

The focused test exercises the same rendered window/component tree and pointer path, but I did not open a separate live scratch `docket ui` window; this test-only made-up pull is not injectable into that app without extra fake-client setup.

**Verified at final head:**

- `D=$(mktemp -d /var/tmp/docket-4u1-data-final-focused.XXXXXX); T=$(mktemp -d /var/tmp/docket-4u1-tmp-final-focused.XXXXXX); XDG_DATA_HOME="$D" TMPDIR="$T" CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 nice -n 19 /home/rpmessner/.cargo/bin/cargo test -p docket-window --lib input_tests::pull_buttons::owner_unfixable_picture_offers_send_back -- --exact --nocapture` — passed (1 test).
- Negative control, same command with the `s.hit("Send back")` call temporarily removed — failed at `assert!(saved.is_some())`, as required. Restored the click afterward.
- `git diff --check origin/main..HEAD` — passed.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, with `XDG_DATA_HOME=/var/tmp/docket-4u1-data-final.idUztm` and `TMPDIR=/var/tmp/docket-4u1-tmp-final.YY3O9w` — passed on Rust 1.101.0 after merging origin/main through #705 (1143 window tests passed; all remaining gate checks passed).

No diagnostics remain. Commit: `2785cfe6` (`Isolate send-back click persistence test`); subsequent main merges are included in the worktree head.
