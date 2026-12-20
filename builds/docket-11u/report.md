# docket-11u build report

## What changed

`Repository::with_write_lock` still takes `.docket-write-lock` before `.foreman-write-lock` and releases them in reverse order. It now uses guards that release on success, error, or panic unwind. A killed process cannot run its guards, so the next writer checks the recorded PID and process start before recovering the lock.

`docket-platform/src/write_lock.rs` builds the owner record inside a private staging directory, then publishes the whole directory with a no-replace rename. Old `mkdir` writers still contend on both names. The advisory lock and inode check prevent a second recovery from moving a successor's lock. CLI contention errors name the lock path, PID, executable, and age when known. Old ownerless locks and unreadable or unverifiable records are left in place. There is no `docket unlock` command or change to the window's existing message.

## Evidence

- RED on `9d4c274f`: `cargo test -p docket-cli --no-default-features --locked --test write next_cli_write_recovers_after_killed_writer` killed and reaped a writer after its callback signaled readiness. The next `docket stage` exited 2 with `.docket-write-lock: File exists (os error 17)`.
- RED on the same base with `--test write writer`: the next write after panic unwind failed with the same error. The live-holder test confirmed both directories remained, but failed because the diagnostic lacked the holder's PID and age.
- GREEN on Linux: `cargo test -p docket-cli --no-default-features --locked --test write --test read` passed 29 Rust tests, including the CLI contract suite. The SIGKILL test now observes the new `stage` value in the ticket. The panic, live-holder, and legacy-lock tests pass.
- GREEN on Linux: `cargo test -p docket-platform --features client --locked write_lock` passed three tests. They cover a reused PID, an unreadable owner, and a stale handle held by a second recovery after the successor acquires the public name.
- `docket check` returned `valid: true` with no errors and existing work-branch and ticket warnings.

## Review findings

### Standards

No open findings. The platform crate contains the OS calls and owner format. Core keeps lock order and the existing busy-error classification. Fixed lint findings for implicit error discards, direct writes, and import placement. The guard has one cleanup flag; there is no application workflow or retry loop.

### Spec

No open findings against the brief. A readable record and confirmed process death or replacement are required before recovery. The operator hint says to verify that no docket or foreman writer is using the checkout before moving an unverified lock. A new unlock command and window shutdown changes are out of this build.

### Risk

The safety claim reached level 4 on Linux. The live process test proves a competing CLI write cannot take either lock. The stale-handle test proves a second recovery cannot rename the successor's directory. The legacy test proves no-replace publication cannot overwrite a `mkdir` lock. The gate also ran the window suite without changing its error presentation.

macOS runtime is not verified. `cargo clippy -p docket-platform --features client --locked --target aarch64-apple-darwin` passed on Linux. On `work_mac`, run the `--test write` and platform `write_lock` commands above against a local checkout. Check that APFS directory locking and exclusive rename work, that a live holder's PID and age appear, and that a retry succeeds after SIGKILL. macOS `ps lstart` has one-second resolution, so a PID reused with the same reported start time is treated conservatively as still held. A kill around publication or cleanup can leave a private scratch directory in the Git dir, but its name cannot block writers.

## Final gate

Passing HEAD: `f5a4a1f07d4b01b159152cb07234d588b7067dba`. The worktree is clean and contains the cached integration tip `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc`. The sole required gate was recorded at this HEAD:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-11u --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-11u: ok
gates fix/docket-11u-write-lock: ok
```

Exit 0. The receipt is `builds/docket-11u/gates.json`. Gate terminal `t43v` exited; no test-agent terminals or previews were started.
