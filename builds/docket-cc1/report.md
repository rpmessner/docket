Moved the five affected test modules to the ends of their files and replaced the two unnecessary `Box::pin` calls with local `std::pin::pin!`. Also removed the redundant `BufReader` around `StdinLock` in `crates/docket-cli/src/connect.rs`, per coordinator direction.

Changed files: `crates/docket-core/src/config.rs`, `crates/docket-core/src/herdr.rs`, `crates/docket-core/src/slots/history.rs`, `crates/docket-window/src/backlog.rs`, `crates/docket-window/src/menu/popup.rs`, `crates/docket-window/src/pulls/images/queue.rs`, and `crates/docket-cli/src/connect.rs`.

Verification: merged `origin/main` through `e3564807` (#699). Replaced the two `String::from_utf8_lossy` calls in `crates/docket-cli/tests/window_address.rs` with checked UTF-8 decoding. On Rust 1.101.0, `scripts/gate.sh` passed completely: Clippy, 1,254 tests, cargo-deny (including advisories), lint floor, text guard, and script tests. The seven slot-window tests passed on this run, though they have failed on other runs as a documented clean-main baseline.

Nothing visible changed. No known unfinished work.
