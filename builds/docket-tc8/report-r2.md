# docket-tc8 — integration merge

Head `f5e93b4b259677ee4cbd3ebab21a075fd8a5d802` merges `origin/feat/docket-dnc.37.3-split-desk` (`cd2a0e83ea0b2d0312e5ce76a422d8fb86b178e0`) into `feat/docket-tc8-paired-sessions`. Clean worktree, not pushed.

- `crates/docket-core/src/coordinator.rs`: kept the integration branch's scoped candidate selection, malformed-scope handling and shared `label_route`. Moved the owner-chat exclusion to the legacy repo address lookup so a configured hint cannot send notices to chat. The automatically merged global lookup also excludes chat.
- `crates/docket-core/src/coordinator/link.rs`: retained checkout and scope matching for live and ended coordinators. Excluded owner chat from candidates in every scope. Only repo links look up chat, and only an unscoped owner chat can match. No pairing decision for scoped coordinators; no scoped Start or Focus added.

## Verification

Extended `conflicts_candidates_and_recovery_are_local_to_one_initiative` with unscoped, scoped and malformed-scope chat terminals and a legacy hint pointing to chat. Passed, including independent recovery and candidate counts. Paired local controls, notice delivery, remote launch/replay and remote chat focus tests passed. No live sessions started.

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Log: `/tmp/tc8-r2.log`. Advisories, bans, licenses, sources and lint floor OK. Text guard OK (994 tests, 0 expectations); Python 10 and 14 tests OK. Main-checkout `docket check` valid, 0 errors, 84 warnings. `git diff --check HEAD^2...HEAD` clean.
