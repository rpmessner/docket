# docket-tc8 — resolve conflicts with scoped coordinators

Pull request 278 conflicts with the integration branch: pull request 276 (docket-8i6.1, scoped coordinators) merged and also changed `crates/docket-core/src/coordinator.rs` and `crates/docket-core/src/coordinator/link.rs`.

1. Merge `origin/feat/docket-dnc.37.3-split-desk` into `feat/docket-tc8-paired-sessions` and resolve both files. Keep both behaviours: 8i6.1's scope matching (live and ended coordinators matched by checkout and scope; no scope means repo; malformed scope never repo) and your paired chat lookup (chat is never a coordinator candidate or notice destination). Read `builds/docket-8i6.1/report.md` in the main checkout for what 8i6.1 exposes.
2. If paired Start or Focus for a scoped coordinator would need a decision (for example which chat goes with which scope), do not decide it: keep chat pairing for the repo coordinator only and say so in the report.
3. Run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.
4. Report in `builds/docket-tc8/report-r2.md` with the new head SHA and how each conflict was resolved; send `[docket-tc8 report] PATH`.

Same boundaries: commit, never push.
