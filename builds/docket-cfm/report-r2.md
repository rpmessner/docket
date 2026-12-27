# docket-cfm report, round 2

## What changed
Commit 44a22f09 changes only the test `live_orphaned_holder_is_resolved_via_proc_fd` in `crates/docket-platform/src/gate_locks.rs`. No product code changed this round.

1. **It explains itself.** Every assertion after the poll now prints one report. The report holds the full `inspect` result for the waiter (kind, holder pid, command, worktree), the sleep's real pid, the sleep's `/proc/<pid>/comm`, and the `comm` of the holder that `inspect` returned. `GateHolder` has no `comm` field, so `comm` is read from `/proc` directly.
2. **It asserts identity.** The orphan is started as `sh -c 'sleep 30 & echo $!'` with stdout piped. The test reads one line (the sleep inherits the pipe, so it can't wait for EOF) to get the pid. It polls for `holder.pid == sleep_pid` for up to 20 s. The `contains("sleep 30")` check stays as a secondary assertion with the report attached.
3. **Cleanup always kills the sleep by that pid**, whether or not `inspect` found it. Before, cleanup killed only the holder `inspect` reported, so a failed poll could leave a sleep behind.

## Evidence
- **Gate conditions repro:** the full `docket-platform` lib test binary (all tests in parallel, `RUST_TEST_THREADS=3`, `TMPDIR=/var/tmp`) ran 20 times in a row under 64 `yes` burners at nice 19. Machine load was already 13-20 before the burners. Result: **0/20 failed**. Loop script: `/var/tmp/docket-cfm-load-flakes/loop2.sh`, logs `r2-*.log` in that folder.
- **Not reproduced:** I never saw the old form fail, in either round. The publish failure (`gate-fail-3.log:1827`) therefore has no printed holder yet. The cause is unconfirmed, so 0/20 doesn't prove the old failure is gone. If it fails again at publish, the assertion message names the holder `inspect` returned. I'd look for these causes:
  - `inspect` returned the `sh` or `flock` pid instead of the sleep.
  - It returned no holder pid (0).
  - The sleep's `/proc/<pid>/fd` wasn't readable.
  A wrong holder would be a real `inspect` bug, which is product work for you to decide.
- **Why the old failure may differ:** the old poll matched on command text, and `format_command` falls back to `comm` when argv is empty or unreadable. A holder whose argv couldn't be read at that instant would never match "sleep 30", even though it was the right process. Matching on pid removes that case. This is a hypothesis, not a finding.
- Clippy (`-D warnings`, docket-platform `--all-targets`) and `cargo fmt --check` are clean.
- Full gate at 44a22f09 (the brief's four-gate command, including `scripts/gate.sh`): `gates fix/docket-cfm-load-flakes: ok`, exit 0.
- Recorded gates at 44a22f09, run from `~/dev/utils/docket`: `python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-cfm --gate '<c1>' --gate '<c2>' --gate '<c3>'`, with these three commands in order:
  1. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-platform --lib gate_locks`
  2. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --bin docket slots::window`
  3. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-window --lib mermaid`

  Result: `gates fix/docket-cfm-load-flakes: ok`, exit 0.

## Review
- **Standards:** clean. The test uses no `#[allow]`, no `unwrap` beyond the test's existing style, and no arithmetic side effects.
- **Spec:** items 1 and 2 are done. For item 3 I ran the gate's conditions but couldn't reproduce the failure (see above).
- **Open:** the sibling `gate.sh without flock` test in the same file keeps its fixed 150 ms sleep and `contains("sleep 5")`. It has the same shape as the old failure. I didn't touch it because it's out of scope. I'd file it as follow-up work.
- The merge of main (`8de17261`) and the publish commit (`be88fbf6`) are kept.
- Round 1 commits: 63f05f84, 14c8c259, 3517c5aa. Round 2: 44a22f09. The `cfg!(test)` 60 s mermaid deadline from round 1 in `crates/docket-window/src/mermaid/native.rs` still stands and still needs your approval, since it's a product file.

## Terminals and processes
- Terminals t8g8 and t8gn exited 0. I killed none.
- The `yes` burners were stopped (`pgrep -x yes` = 0).
