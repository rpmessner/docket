# docket-xsr catalog routing fix

Commit `3fe6b405` fixes the gate failure at `09a9e3cb`. `docket connect` has its own `Job::Connect` catalog entry and uses the regular job dispatcher. Both `connect` and `connect --schema` are now in the exhaustive route test. No exemption, schema change, or consumer contract change.

Reproduced the `catalog_routes_keep_their_jobs` panic before the fix. All 65 tests in `cargo test -p docket-cli --no-default-features --locked --bin docket` passed afterward. Workspace Clippy with warnings denied, format check, 13 connect tests, CLI and core contract and slot suites, `verify-slots`, question and ticket-state tests, and `docket check` passed. The generated schema still matches the pinned fixture byte for byte.

No additional merge from main and nothing pushed.
