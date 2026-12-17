## Summary

Docket now skips addresses containing `/` before `hc get` in live snapshots and coordinator history. Peer terminals no longer spend the local query budget or supply global coverage.

The only other `hc ls` reader, `stopped_addresses()`, also reads live status. It now excludes peers so an idle peer cannot count as a stopped local build. Coordinator, stalled, and window consumers use the filtered snapshot. `hc machine ls` lists machines, not terminals, and explicit remote Focus remains separate.

## Evidence

- Before on `75fe1c4`: the PR 267 test got `Some("peer/t2")` instead of `None`. The stalled-board regression listed a report for idle `peer/t8`.
- After on `13d0594aa2e2bb1683c57e21e57b2768a3dc9f18`: all 23 remote and stalled CLI tests passed. The fixture recorded a local `get` and no peer calls, live or finished.
- Integration merge already up to date. `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0: 975 Rust test passes including the boundary rerun, 0 failures; deny OK, lint floor OK, text guard OK (983 tests, 0 expectations), Python 10 + 3 OK. `docket check` valid with existing record warnings. Clean worktree.

## Merge Danger

**Door:** two-way

**Blast Radius:** local

Revert the commit to restore the old listing behavior. No migration or wire changes.

## Review notes

- Standards: no findings. One private predicate, no lint exceptions or new dependencies.
- Spec: no findings. All three local listing readers covered. No changes to machine discovery or remote commands.
- Risk: no findings. Filtering is limited to local observations. `test input_tests::machines::far_coordinators ... ok` verifies Focus still passes `work_mac/t7`; all 11 machines input tests passed.
- Not verified: real peer latency or a live window (fake hc only, as required). No scratch terminals started. No remaining build work.
