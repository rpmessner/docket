## Summary

Tickets: docket-e7x.11

Adds `docket updater check-in-forget NAME --json`, which removes one machine from the enrolled list (`checkins.json`) under the same lock and atomic write as `record_in`. It prints that a machine still enrolled returns at its next check-in. It refuses a machine that checked in within the stale limit (15 minutes) and fails clearly on an unknown name. Names match exactly, so `Old-Mac` and `old-mac` are different machines.

Name chosen: `check-in-forget`, beside the existing `check-in`, `check-ins` and `check-in-table` verbs. The name goes before `--json`, which is the same position other `updater` verbs use. No `--force`: fresh machines are refused.

Files: `crates/docket-core/src/checkins.rs` (`Registry::forget_in`), `crates/docket-cli/src/checkins.rs` and `main.rs` (command), tests in both crates, and two README lines beside the revoke instructions.

## Evidence
- Core tests (`cargo test -p docket-core --test checkins`, 14 pass): stale entry removed with other machines byte-identical; fresh machine refused and file bytes unchanged; unknown name is `NotFound` and a different case is a different machine; one thread forgetting while five record check-ins loses none.
- CLI test (`cargo test -p docket-cli --test checkins`, 5 pass): end to end in a scratch data dir. Stale removed, fresh refused, unknown and wrong-case names fail, the output carries the "returns at its next check-in" note.
- Final gate (`closeout.py gate docket-e7x.11 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`): ok. The first two runs failed on clippy in my new test (`from_utf8_lossy` banned, then a redundant clone). Both fixed.
- Recorded gate command: `closeout.py gate docket-e7x.11 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`, passing at HEAD `baf40be7`.
- Tests ran against scratch data dirs only. The real `checkins.json` was not touched.

## Merge Danger

**Door:** two-way

**Blast Radius:** updater

Low. A new verb and one new `Registry` method. `record_in`, the registry format and the window are unchanged. The only data-destroying path is the new command, and it refuses anything checked in within 15 minutes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
