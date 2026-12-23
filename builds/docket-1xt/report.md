# docket-1xt build report

## Change

`crates/docket-platform/src/executable_fixture.rs` now stages each fake executable in a private temporary directory beside its destination. Only a child shell opens the file for writing. The test waits for the shell to exit, sets mode `0700`, and renames the finished fixture into place. Closing and renaming from the test process alone would not suffice: a sibling fork can retain the write descriptor until it execs.

This uses the ordering from docket-hkf / PR #279. It covers fake `op` (`op.rs`), `curl` (`https.rs`), and `gh` and `git` (`checkout.rs`). Script bodies, assertions, deadlines, and production code are unchanged. `gate_locks.rs` is unchanged: that test executes `bash` and reads `gate.sh` as input, rather than executing the fixture inode.

## Evidence

Ran 50 rounds per row on Linux, five `op::tests` per round, with `RUST_TEST_THREADS=3`. Each baseline failure was `ExecutableFileBusy` instead of `TimedOut` in `a_slow_op_times_out_at_the_deadline`.

| Profile | Base `09095a45` | Final `1131af9a` |
| --- | ---: | ---: |
| Dev | 2/50 (rounds 20, 36) | 0/50 |
| Release | 6/50 (rounds 4, 8, 13, 20, 27, 50) | 0/50 |

Each round ran the following command with `profile=dev` or `profile=release`. The loop checked both exit status and `5 passed`; initial commands without `--features client` selected no `op` tests and were not counted.

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --locked --profile "$profile" -p docket-platform --features client --lib op::tests --quiet
```

A synchronized Linux fork probe confirmed the mechanism: `parent closed and renamed; fork still holds writer: Text file busy`. After that child exited, the same file ran. The test patch removes the writer from the process that runs the parallel tests.

The final patch also passed the focused platform suite (49 unit tests and 3 integration tests), focused Clippy with warnings denied, workspace format check, and `docket check` (valid; existing unrelated claimed-without-worker warnings).

## Final gate

Ran from `~/dev/utils/docket`; closeout ran the gate in the assigned worktree:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1xt --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output (exit 0):

```text
check_gate docket-1xt: ok
gates test/docket-1xt-op-fixture-race: ok
```

`builds/docket-1xt/gates.json` records the single gate command, exit 0, at HEAD `1131af9a684d7cb4df9ed35e453f4f1369f6ac5d`. The earlier gate (`gate-fail-1.log`) rejected five unwraps in the helper; the second commit returns those errors to the tests, with no lint suppression.

Commits: `68983e489f085db7047a7afdfc84c476d2fcc98d` and `1131af9a684d7cb4df9ed35e453f4f1369f6ac5d`. Worktree clean. Nothing pushed.

## Review notes

Reviewed the diff from `09095a451a59766db9c4a1eefb14241181330e9e` to final HEAD, in order:

- **Standards:** Fixed the Clippy findings above. No open findings. The helper is test-only and uses existing dependencies.
- **Spec:** No open findings. The three platform fixture sites use the new writer; the tests still exercise the same production paths. No retry, sleep, or ignore added.
- **Risk:** No open findings. Private same-directory staging keeps the incomplete file off the executable path; the child exits before publication, so test forks cannot inherit its writer. The fork probe and the two before/after runs exercised the race on Linux. macOS was not run.

No remaining in-scope work. Similar writers noticed outside scope: `crates/docket-cli/tests/jev.rs` (fake curl, op, and `executable`), `crates/docket-window/src/pulls/tests.rs` (`stub`), and `crates/docket-core/src/owner_ops/tests.rs` (fake forge). Not changed or tested for this race individually.

Herdr terminals for close-out: `t72f`, `t72g`, `t72j`, `t72k`, `t72n`, `t72q`, `t72s`. All exited. No child agents, preview, or scratch windows started.
