# docket-4bo.16 — recapture after scoped coordinators

Captured: cd2a0e83ea0b2d0312e5ce76a422d8fb86b178e0 8c6e941a34718eae230df5c04b0758c602ce83dd

Merged the requested #276 base into `feat/docket-4bo.16-far-go` without conflicts or manual edits. The merge commit above is the tested head. The worktree is clean; nothing pushed.

Re-rendered Go, limits and triage at 658 and 1198 through `Request::Shot` using the same `studio_mac` fixture and hover states. Before came from a detached `cd2a0e8` worktree with only the test fixture added; removed it after capture. After came from `8c6e941` after rebuilding the core and window packages to clear stale baseline artifacts.

**0 of 12 PNGs changed** compared byte-for-byte with report-r3. Replaced the six after files in `evidence/`, left the identical before files and unchanged `manifest.json` in place, and verified every file against its recapture.

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. All 598 window tests and 20 remote integration tests passed, as did cargo-deny, lint floor, text guard and Python checks. Log: `.pi/r4/gate.log`. `git diff --check cd2a0e8..HEAD` passed.

**Publication note:** integration advanced again during the gate to `df8fcecd5ad17f25c8b9a8ea1dd5357318a28d94` (#274). That newer tip is not part of this capture or gate. Report-r3 still covers the implementation and trial.
