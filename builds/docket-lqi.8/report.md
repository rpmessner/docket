# docket-lqi.8 — interaction journal

Clean at `27ec10b8c7866f8a80956ce59f3413211fa2e944` on `feat/docket-lqi.8-journal`. Merging `origin/feat/docket-dnc.37.3-split-desk` reported already up to date at `75fe1c4d00e4e142cb0870549e49fe04338ab02a`.

The demonstrated gap was test coverage. No production change. Three new window tests exercise the `ui events` request handler, not a live socket or a visible window.

## Evidence

- Two independent writers start together at the 4 MiB boundary. Following the saved cursor returns the unread tail first and all 128 new JSON records once, in each writer's order. The inode changes; the next poll is empty. Lock and both segments are 0600.
- Linked lock and segments return errors without disclosing or modifying the target. Appending refuses a linked lock or active segment.
- Ticket selection continues through a read-only directory, a removed directory and a test-only `StorageFull` error just before writing. The next successful selection produces events again. No disk was exhausted.
- `docket check` valid with existing ticket warnings. `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0. Final output highlights:

```text
test result: ok. 592 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 116.20s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
tests::platform_names_stay_in_platform ... ok
text guard ok (985 tests, 0 expectations)
Ran 10 tests in 0.258s
OK
Ran 3 tests in 0.000s
OK
```

## Review notes

- Standards: fixed the initial Clippy findings and moved Unix fixtures into the boundary check's designated `tests.rs`. No open findings.
- Spec: M8 journal checks passed on Linux. No writer defect reproduced. Darwin execution outstanding; no owner step needed.
- Risk: all changes compile only in tests. The failure marker lives in a temporary journal directory. No wire, persistence, public API, locking or config changes. The race uses separate opens in two threads, not separate processes. No open findings.

## Remaining verification

`cargo check --target aarch64-apple-darwin -p docket-window --tests --locked` stopped in `gpui_platform_apple` because its build script only generates `shaders.metallib` on Apple hosts. Coordinator: after pushing, run `gh workflow run macos.yml --ref feat/docket-lqi.8-journal -f full=true` and check the Window tests step. The default job only compiles these tests. No hosted run, Mac access, child terminals, push or PR by this build.
