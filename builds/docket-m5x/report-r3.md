# docket-m5x — round 3

Merged split-desk at `3abd2c9bd2920d79f2aa452cbf8727119356c74b` in `b0906354aded996918949b6f62487ded097230b6`. Then merged the coordinator’s newer tip `88e64ddc9a5a57ef6fc61a961a9bbc6fe5f72c7d` without conflicts. **Passing HEAD: `a8a93c16d57ac1b63a50b67babb4fc9c819044d5`.** The SSH fetch returned `Permission denied (publickey)`; the cached origin ref already matched the announced SHA exactly. The worktree is clean. Nothing pushed.

## Conflict resolution

- `crates/docket-core/src/config.rs`: Normal lookup and typed merge settings share the loader for Docket’s two registry files, named by `REGISTRY_FILES`. The overlay still merges `type` and `protected_paths`. The missing-registry diagnostic still names `projects.toml` and shows how to create it. No Foreman fallback or notice.
- `crates/docket-core/src/repository/write.rs`: Kept `WriteLock` acquisition and release, including owner diagnostics and stale-lock recovery, for `.docket-write-lock` only.
- `crates/docket-cli/tests/commands.py`: The concurrent linked-store test accepts the new contention diagnostic only for `.docket-write-lock`. The auto-merged live-writer test in `crates/docket-cli/tests/write.rs` now checks the single lock and preserves the PID and age assertions.

`d13364c9` updates only the two requested lines in `docs/platform.md`: normal lookup uses Docket’s files, and `docket registry adopt` is an explicit copy. `f9341ce2` fixes the gate’s Clippy finding by matching `Ok(Some(repos))` explicitly. Neither follow-up changes the lock or actor behavior.

## Evidence

109 focused Rust tests passed after the second integration merge, including the three fallback regressions, explicit adoption, lock contention, recovery after a killed writer and unwind, and the typed merge verdicts with the new head-check cases. The Python linked-store test also passed. Commands from the build worktree:

```sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --locked -p docket-platform -p docket-cli --no-default-features --test directories --test boundary --test registry --test documents --test write --test foreign --test receipt
python3 -B crates/docket-cli/tests/commands.py "$PWD/target/debug/docket" Commands.test_linked_store
```

`docket check --json` in the main checkout returned `valid: true`, no errors, and unrelated ticket and work-branch warnings.

Exact final gate command list (one command):

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-m5x --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-m5x: ok
gates feat/docket-m5x-drop-foreman: ok
```

`builds/docket-m5x/gates.json` records exit 0 for `a8a93c16d57ac1b63a50b67babb4fc9c819044d5` against `88e64ddc`. Earlier attempts: Clippy rejected `Result::ok` in `gate-fail-4.log`, fixed in `f9341ce2`. The other two attempts were canceled while waiting for a slot because a new head was needed (`gate-fail-3.log`, `gate-fail-5.log`). Command terminals `t4f5`, `t4fc`, `t4gf`, `t4gj`, `t4gm`, `t4hc`, and `t4hd` exited. No child agents or scratch windows were started.

## Review

- **Standards — ready.** Fixed the one Clippy finding. `git diff --check 88e64ddc...HEAD` passed. Whitespace warnings against the brief’s older base (`793ad202`) come from unrelated build reports; no cleanup. The previously published ticket records, including the `docket-nwi.25` closure present in this branch’s ancestry, were left alone.
- **Spec — ready.** The focused CLI tests cover missing Docket registry despite a present Foreman registry, Docket-only checkout locking, and ignored `FOREMAN_ACTOR`. Docket’s registry, writer contention and `DOCKET_ACTOR` still work. The crates and platform-doc patch had the same stable patch ID before and after the second merge. Unrelated integration changes were not re-reviewed.
- **Risk — ready for coordinator checks.** Real CLI subprocesses prove the retained registry, typed verdict and single-lock behavior in scratch repos. A Foreman-only machine still needs explicit adoption, and old Foreman writers no longer coordinate through Docket’s checkout lock. This build did not verify the owner’s `work_mac` relaunch or listing; the ticket records that `projects.toml` exists there, with the owner step still open. The merge and follow-up commits require approval at the new head.

### Foreman references left on purpose

- Explicit registry adoption and its help, source files and tests. It does not participate in normal lookup.
- The imported lock implementation’s advice to check for old writers before manually moving a lock; that message neither reads nor takes the old lock.
- Existing hook path and cutover warning, historical stage records and behavior comparisons, opt-in parity and corpus tools, the pinned platform boundary test, and regressions that supply the retired inputs. Those are outside the three fallbacks.
