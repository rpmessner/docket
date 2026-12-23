# Pull observation lock and error reporting

Commit `f689e519c170ac794bb25cfc84e32e882de324e8` on `fix/docket-p9m.19.8-obs-lock`. The worktree is clean.

`crates/docket-core/src/pull/observations.rs` now uses `capacity::lock_within` with the existing two-second `LOCK_WAIT`. The old `try_lock()` returned `WouldBlock` as soon as another handle held the lock, before any observation could be written. The wait covers brief contention such as an inherited lock between fork and exec. Row contents, filtering, deduplication, and writes are unchanged.

`crates/docket-window/src/pulls/forge.rs` writes the repository slug and recording error to stderr, where the window already reports background failures. The recorder remains in `Shell::read_pulls`'s `cx.background_spawn` (`crates/docket-window/src/pulls.rs:678–684`), off the paint path. A recording failure does not turn a successful pull listing into an error. No window copy or layout changed.

## Evidence

- `cargo test -p docket-core --lib pull::observations::tests::records_a_pin_when_a_busy_lock_is_released` failed before the fix with `Ok(Err(Kind(WouldBlock)))` while a second handle held the lock (`t627`). After the fix it waited for release and the expected row landed on disk.
- `cargo test -p docket-core --lib pull::observations` passed 30 consecutive runs: **0 failures in 30 runs**, 2 tests per run. Host one-minute load was 36.98 at the start and 36.45 at the end on 16 available cores (`t62f`).
- `cargo test -p docket-window --lib pulls::forge::tests::reports_an_observation_recording_failure_to_stderr` forced a real recording failure with an invalid UTF-8 journal in a scratch data directory. Before the fix, stderr was empty (`t629`). After the fix, the subprocess exited successfully and stderr contained the repository and underlying error (`t62c`, final check `t62h`).
- `cargo test -p docket-window --lib pull_refresh_records_pin_changes_without_reading_capacity` passed (`t62m`). `cargo fmt --all --check`, `git diff --check`, and `docket check` also passed. `docket check` reported existing warnings about unrelated records.

## Review notes

- **Standards:** Reused the shared lock wait and the window's stderr pattern. The window test uses a subprocess to isolate `XDG_DATA_HOME`. Replaced the initial fixture's direct `fs::write` call and lossy UTF-8 conversion before the final check. No open findings.
- **Spec:** The contention test reads the saved row after releasing the lock. The failure test checks the actual stderr output. The diff is confined to the recorder, its tests, and the window adapter. No open findings.
- **Risk:** A held lock can delay the background pull refresh by up to the shared wait; it does not block paint. The existing refresh test verified that the background path still records changed pins without reading capacity. The row-format and deduplication regression passed on every repeat. No open findings. The contention test uses a separate handle rather than relying on fork timing. Verification ran on Linux; macOS was not run.

## Final gate

Ran from `~/dev/utils/docket` in `t62n`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.8 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The recorded command list contains `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. `builds/docket-p9m.19.8/gates.json` records exit 0 at `f689e519c170ac794bb25cfc84e32e882de324e8` against base `6ee38e4a65850acb191ccfe78d667acd3f6b8841`.

```text
check_gate docket-p9m.19.8: ok
gates fix/docket-p9m.19.8-obs-lock: ok
```

No build work remains. No preview, scratch window, or child agent was started. Command terminals `t627`, `t628`, `t629`, `t62c`, `t62f`, `t62h`, `t62m`, and `t62n` have exited.
