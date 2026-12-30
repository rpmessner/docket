# Do first: post-merge verification

Merged `origin/main` through `0f2ebb39`. The approval feedback link and **Do first** menu item now use the shared kit required by #661. The approved layout and keyboard behavior are unchanged. See [the build report](report-r2.md) for how to try it.

Captured: 0f2ebb393cf44131e00dd5699196ead12af3e1aa 5a99dd3da363e1563db55a6c02e9570d387c4b16

[Six matched pairs](evidence/manifest.json) recaptured at 1600 × 900 in private Sway. Both binaries used the normal `cargo build -p docket-cli --locked` profile and were built in separate target directories. The captures used made-up projects and isolated window and Herdr endpoints. Keyboard focus return, Undo, save retry and the foreign approval link were checked again.

On the final head, `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 with `DOCKET_CAPACITY_EXHAUSTIVE=1`. `docket check` reported no errors.

The dedicated slot suites ran on pre-merge head `89988088`. Neither merge nor the shared-kit fix changed the slot ranker or models.

| Command | Result |
| --- | --- |
| `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-slots/verify-slots.sh` | Exit 0: 6 capacity-model tests and 4 binary lock tests passed. |
| `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh` | Exit 0: 15 tests passed. The largest search covered 410,204 states and 2,718,835 steps. |

Worktree clean. No scratch window remains open. Nothing pushed.
