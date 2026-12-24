## Summary

Running the docket-window tests no longer piles up threads. Every window test built its own headless GPUI platform just to get a text system. That platform's dispatcher threads outlive it, at about 25 per test. `docket_platform::headless_text_system()` now builds the platform once per process and shares its text system. Change: `crates/docket-platform/src/desktop.rs` only (non-macOS branch). No test files touched and no tests skipped.

## Evidence

Sampling: test binary alone under `nice -n 19`, `RUST_TEST_THREADS=3`, `/proc/<pid>/status` Threads and VmRSS every 0.5s. The sampler killed the run above 500 threads.

| Run | Peak threads | Peak RSS | Time |
|---|---|---|---|
| Before, full run | 555 within 3s, aborted by the sampler | 409 MB at abort | aborted |
| Before, `input_tests::approved_work` (16 tests) | 401 | 391 MB | 3s |
| Before, `input_tests::answered::withdrawn` (4 tests) | 121 | 121 MB | 1s |
| Before, a single test | 1 | 8 MB | 1s |
| After, full run (1136 tests) | 32 | 940 MB | 296s |

- Threads grew by about 25 per test and never fell (4 tests → 121, 16 tests → 401). The 2812 runnable threads and 4.9 GB the owner saw is what an unaborted run reaches.
- After the fix the count stays at the baseline plus the three test threads. All 1136 tests pass.
- The full "before" run was not completed, on purpose, because it would stall the desktop.
- Final gate, at HEAD `4a4aa71a7c6749816eb7ffc8604f32f2c5e36cdf`: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.58 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` printed `gates fix/docket-nwi.58-test-threads: ok`. An earlier run failed `clippy::clone_on_ref_ptr`. That is fixed in the second commit, and the gate passes at that HEAD.
- Commits: one for the fix, one for the clippy follow-up (HEAD is `4a4aa71a`).

## Merge Danger

- Low. The change touches test support only, but `headless_text_system` is `pub` in docket-platform. Its other callers are docket-platform's own capture path and the tests.
- All callers now share one text system per process. The tests passed with that sharing, including font pinning, so no per-app state leaked between them.
- macOS keeps its per-call `AppleTextSystem::new()`, which is cheap and does not start a platform. I could not run it here, so it is unverified.
- No product type leaks threads.

## Review notes

- Standards: the fix is a small edit in the existing function, with no new abstraction or helper. The `Arc::clone(...)` form follows the repo's clippy deny list.
- Spec: peak threads, RSS and run time are before and after, a full run keeps a small steady thread count, and all tests pass.
- Risk: the shared state is a `OnceLock<Arc<dyn PlatformTextSystem>>`, which needs `Send + Sync`, and it compiled. I did not exercise the gate's `--features` variants beyond the workspace gate.
- Unverified: macOS behaviour.
- Discovered work: none.
