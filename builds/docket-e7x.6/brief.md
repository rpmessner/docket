# Brief: docket-e7x.6

## This build
- Ticket: docket-e7x.6
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-e7x.6-mac-unwind on fix/docket-e7x.6-mac-unwind
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-e7x.6-mac-unwind
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-e7x.6/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
The macOS debug and test builds link without the `ld: __eh_frame section too large (max 16MB)` warning, so the full Mac check reaches and passes "Compile workspace tests without opening a window" and "Window tests" again. Linux and release builds are unchanged.


## Read first
- `AGENTS.md`; `docket show docket-e7x.6` in `~/dev/utils/docket`.
- Where the workspace sets build profiles, `build.warnings`, linker flags and target settings (`Cargo.toml` profiles, `.cargo/config.toml` if present); `scripts/mac/check.sh` (read only: it is protected).


## Tickets
docket-e7x.6

## Skills
- `diagnosing-bugs`: you cannot link for macOS here. Find what the macOS debug link needs from documentation you trust for this Rust and ld64 version, or by measuring the `__eh_frame` size of the Linux debug test binary before and after the change as a proxy (`.eh_frame` with `objdump -h` or `readelf -S`). Report the measurement.
- `verify-before-claiming`.


## Decisions already made
- Do not allow `linker_messages` warnings in general, and do not drop `build.warnings`.
- Prefer a fix that shrinks what the debug build emits on the Apple target only (for example a smaller `debug` level such as `line-tables-only` for dev and test profiles on macOS, or splitting a large test binary), over linker flags that hide the warning. Say why you chose it and what it costs a developer on the Mac (debugger detail).
- If the change touches a protected file (lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`), ask me first.
- The Mac check is done by the work_mac checks session, not you: report the head and I ask it to run `scripts/mac/check.sh --full`, including on the docket-e8q branch rebuilt on your fix.


## Scope and boundaries
- Build configuration only; no product code.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). That main currently fails the full gate on a test file from pull request 505; docket-p9m.19.9 fixes it and is about to publish. If your gate fails only on `host_protocol_stays_in_forge` or the text guard's `#[ignore]` lines in `collision_model.rs`, stop and tell me instead of fixing them.
- The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings: docket-vra (Mac path fix), docket-nwi.43, docket-raf, docket-nwi.41, docket-mrx.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Linux debug test binary `.eh_frame` size measured before and after, and the gate passes.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.6 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-e7x.6 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-e7x.6 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-e7x.6-mac-unwind. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
