# docket-g33 report: parking test WouldBlock

## Summary

Cause: `capacity::edit_config` took the config lock with `try_lock`. `flock` is per open file description, and a concurrent `fork` in the same process briefly holds a copy of the lock descriptor until `exec`. A `try_lock` in that window reports `WouldBlock` with no competing writer. `parking::change` goes through `edit_config`, so the parking test's own sequential calls hit it under load.

Fix (product): `edit_config` waits for the config lock through one shared helper, `capacity::lock_within`. It retries `try_lock` every 5ms for up to 2s, then returns `WouldBlock` as before. The 2s bound outlasts a fork-to-exec window and keeps a window handler from freezing behind a hung holder.

Commits on `fix/docket-g33-parking-flake` (base `453743d6`), not pushed:
- `6b5e81d6` wait for the config lock; red/green test.
- `9f9d51d0` bound the wait to 2s; bound test.

Files: `crates/docket-core/src/capacity.rs` (helper, `edit_config`, `set_global` doc), `crates/docket-core/src/onboarding.rs` (`add_local` doc), `crates/docket-core/src/coordinator/parking.rs` (tests, shared `fixture`).

## Evidence

Loop: docket-core lib test binary, `RUST_TEST_THREADS=8`, 200 runs each.

| Condition | Before fix | After (bounded) |
| --- | --- | --- |
| Unloaded (before fix, 200 runs) | 0/200 | not rerun after bounding |
| Under 12 CPU spinners (`nice -n 19`) | 17/200, all `coordinator::parking::tests::change_reports_unparked_only_on_parked_to_active` with `Err(Custom { kind: Other, error: "WouldBlock" })` | 0/200, zero `WouldBlock` in logs |

Earlier unbounded version, same loaded loop: 0/200. Parking tests alone 50 runs at `RUST_TEST_THREADS=3`: 0/50 (unbounded version).

Mechanism probe (scratch crate in `/tmp/g33/probe`, not in the repo): one thread repeatedly opens, `try_lock`s and drops a lock file while another thread spawns `true` 3000 times. 106,630 `WouldBlock` out of 919,435 `try_lock` calls, with no competing process.

Tests (`cargo test -p docket-core coordinator::parking`): 4 passed.
- `change_waits_for_a_briefly_held_config_lock`: holds `config.lock` for about 500ms. Failed with `WouldBlock` before the fix; passes with the bounded wait.
- `change_refuses_a_config_lock_held_past_the_bound`: holds the lock through the whole call; `change` returns `WouldBlock` (about 2s), then succeeds once released.

Final gate: `closeout.py gate docket-g33` recorded in `builds/docket-g33/gates.json`: command `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0, tip `9f9d51d076a7216f862c7714adb7be68e841a89d` (current HEAD). Closeout printed `check_gate docket-g33: ok` and `gates fix/docket-g33-parking-flake: ok`. Closeout does not print gate.sh's own output.

Clippy (`CARGO_BUILD_WARNINGS=deny`, `--all-targets --all-features`) and `cargo fmt --check` clean. The bounded version avoids `Instant + Duration`, which trips the workspace `arithmetic_side_effects` lint.

## Review notes

Code review of `453743d..9f9d51d0`, in this session without subagents.

- Standards: no open findings. Helper has one caller; comment states the reason and the bound. Clippy clean.
- Spec: cause named and fixed; the 200-run loaded loop shows 0 failures. Parking behaviour unchanged. Bound and retry are in the helper, not in tests.
- Risk, concurrency: a held lock now costs up to 2s of retries before a `WouldBlock` error, instead of an immediate error. A `docket-window` handler (`park_project`) can stall up to 2s in that case, and the error is shown as before. Re-entrancy: none in `edit_config` closures (checked earlier). A crashed holder releases through the kernel.
- Risk, persistence, wire formats, public API: none changed. Signatures unchanged; docs updated for the wait.
- Unverified: the original gate failure output was not captured, so the fork-window cause is inferred from the identical failure site and reproduction under load. macOS not run. The unloaded 200-run loop was not repeated after the bounded change (only loaded).

## Discovered work (not fixed here; coordinator filing separately)

Same non-blocking pattern on lock files dropped and retaken:
- `crates/docket-core/src/onboarding.rs:137` (`try_lock`)
- `crates/docket-core/src/pull/sent_back.rs:128` (`try_lock`)
- `crates/docket-core/src/pull/receipt/store.rs:473` and `:572` (`try_lock`)
- `crates/docket-core/src/repository/blockers.rs:45` (`try_lock_shared`)

## Try it

Not user-facing: nothing a user sees changes (Design: none). No preview, walkthrough or browser checks.

## Process

- No child sessions or terminals started. No `docket` question, hold, release or go commands run on the real repo. No ticket status changed.
- Scratch probe and loop logs are outside the worktree (`/tmp/g33/`). Spinner processes from the load runs were killed and confirmed gone.
