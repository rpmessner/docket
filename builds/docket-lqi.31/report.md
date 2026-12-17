# Report: docket-lqi.31

## Cause and decision (test vs product)
The **test fixture** in `crates/docket-cli/tests/steps.rs` was wrong; the product is right.

- On macOS, `docket_platform::control::runtime()` calls `darwin::private_dir()`, which requires both `XDG_RUNTIME_DIR` (`root`) and `XDG_RUNTIME_DIR/docket` (`root/docket`) to be owned by the current user with exact mode `0o700`. This is an intentional security invariant (established in `docket-lqi.4` / `docket-lqi.23`) so other local users cannot spoof the control socket.
- Commit `c0f23339` (`docket-x44`) added a `123.sock` listener in `tests::pull_hold_names_the_pull_without_a_step_until_merged_or_closed` to assert that `docket pull show` sends `Request::PullFinished(PULL)`. However, `steps.rs`'s `setup(root)` created `root/docket` with `fs::create_dir` (mode `0o755` under default umask `0o022`) instead of `DirBuilder::new().mode(0o700)`, unlike the other CLI socket fixtures (`window_address.rs`, `help.rs`, `install_receipt.rs`).
- On Linux, `control::runtime()` does not check directory permissions, so `notify_finished` connected to `123.sock` and the test passed. On macOS, `darwin::private_dir` rejected `root/docket` (`0o755 != 0o700`), `notify_finished` ignored the best-effort `connect` error, nothing connected to `123.sock`, and the non-blocking `listener.accept().unwrap()` panicked at `steps.rs:161` with `WouldBlock (os 35)`.
- Additionally, `invoke` and `refused_command` in `steps.rs` did not clear `DOCKET_WINDOW_PID`, which would also prevent discovery of `123.sock` if inherited from the environment.

## What changed
- `crates/docket-cli/tests/steps.rs`:
  - Changed `setup(root)` to create `root.join("docket")` with `fs::DirBuilder::new().mode(0o700)`.
  - Changed `pull_hold_names_the_pull_without_a_step_until_merged_or_closed` to allocate `temp` with `tempfile::Builder::new().permissions(fs::Permissions::from_mode(0o700)).tempdir()`.
  - Added Linux-enforced assertions on both `root` and `root.join("docket")` (`mode() & 0o7777 == 0o700`) before binding `123.sock`, removing the redundant `fs::create_dir_all(&runtime)`.
  - Added `.env_remove("DOCKET_WINDOW_PID")` in `invoke` and `refused_command`.

## Evidence
- Linux reproduction (TDD red): adding the `0o700` mode assertions before fixing `setup(root)` failed `pull_hold_names_the_pull_without_a_step_until_merged_or_closed` on Linux with `assertion left == right failed: left: 493 (0o755), right: 448 (0o700)`, reproducing the exact `darwin::private_dir` rejection.
- Focused test (green, including with an inherited `DOCKET_WINDOW_PID=999`):
  - `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_WINDOW_PID=999 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test steps` -> `12 passed; 0 failed`.
- Recorded gate at final HEAD `ea0dc285e1d563dec760e2f3b588c273c48ad2d5`:
  - Command: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-lqi.31 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')`
  - Output:
    - `check_gate docket-lqi.31: ok`
    - `gates fix/docket-lqi.31-mac-tests: ok`

## Review findings per axis (diff against `7c5c9450d97f17372f8ccf8cbabefc59e30115af`)
- **Standards**: Clean. Matches `window_address.rs`, `help.rs` (`894b81a4`), and `install_receipt.rs`. Zero clippy warnings under `CARGO_BUILD_WARNINGS=deny`, `cargo fmt --all --check` clean, no `#[allow]` or lint-floor changes.
- **Spec (`docket-lqi.31`)**: Clean. Touches only `crates/docket-cli/tests/steps.rs`; Linux pull notification behavior and `darwin::private_dir` invariants are untouched.
- **Risk**: Clean. Test-only change; no persistence, wire-format, public API, shared config, or concurrency changes.
- **Unverified on this host**: macOS execution on `work_mac` (Linux host only).

## Commits
- `12af0a4acfd06f4b232bda9ffc4e18a751e924b0` — `Use a private 0700 runtime directory in the pull-hold step test (docket-lqi.31)`
- `ea0dc285e1d563dec760e2f3b588c273c48ad2d5` — `Merge branch 'feat/docket-dnc.37.3-split-desk' into fix/docket-lqi.31-mac-tests` (passing HEAD)

## What the Mac check should run
At HEAD `ea0dc285e1d563dec760e2f3b588c273c48ad2d5` on `work_mac` (via the work_mac docket session):
1. Alone: `cargo test --locked -p docket-cli --no-default-features --test steps pull_hold_names_the_pull_without_a_step_until_merged_or_closed`
2. Three full runs: `scripts/mac/check.sh --full` (3x)

## Remaining work
- Coordinator runs the `work_mac` verification above and closes out `docket-lqi.31`.
- No scratch terminals were started.
