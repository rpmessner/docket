# docket-663 round 2

The full Linux gate passed at `9f3336ac57b19ce9e1176e0f280fc62a8f9985af`. The first Mac run confirmed all six original fixes. The full Mac rerun on the new head is pending.

## Why the Mac receipt tests failed

Run `mac-663-2ce1ad4f` passed steps 1–6 and 8. Step 7 ran the CLI tests without the window and reached six new failures in `receipt.rs`. The test helper invoked `script -qec`, which BSD `script` rejects with `illegal option -- c`.

Commit `4bc27980` changes only `show_text` in `crates/docket-cli/tests/receipt.rs`. macOS uses `script -q /dev/null <binary> pull show <url>`. Linux keeps util-linux `-qec`, with `/bin/sh` and the binary path passed through a quoted environment variable. Both forms run the real CLI in a pseudo-terminal, as the helper in `crates/docket-cli/tests/stalled.rs` already does. No crate, product code, or receipt assertion changed. The causes and Linux evidence for the original six failures are in [the first report](report.md).

## Linux evidence

`cargo test --locked -p docket-cli --no-default-features --test receipt`:

- A temporary BSD stand-in rejected `-c` with the Mac error. The original helper failed the same six tests (35 passed, 6 failed; `t4cs`).
- The stand-in accepted only the expected BSD argument list, then ran the real CLI in a util-linux pseudo-terminal. All 41 receipt tests passed with the BSD invocation (`t4cw`).
- After removing the stand-in from the code and restoring platform selection, the native util-linux run passed all 41 tests (`t4cy`). No stand-in code was committed. This does not replace native BSD verification.

## Review notes

- **Standards.** Reviewed the ticket diff against `9d4c274f` and checked the resulting branch against integration tip `3abd2c9b`. The new helper follows the existing test convention and adds no dependency or lint exception. No open findings.
- **Spec.** The six affected tests still assert the same terminal output and receipt verdicts. The Mac step 7 rerun is the only outstanding acceptance check.
- **Risk.** Only the test command changed. BSD gets literal arguments; the Linux shell gets a fixed command with a quoted binary path and a fixture URL. The native and simulated receipt suites preserved both the CLI's exit-status check and its output checks. No merge policy, persistence, or wire format changed in this round.

## Gate and remaining check

`9f3336ac57b19ce9e1176e0f280fc62a8f9985af` includes the fix and cached integration tip `3abd2c9bd2920d79f2aa452cbf8727119356c74b`. From the ticket checkout root, ran the requested gate:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-663 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The reboot interrupted `t4d1`. The replacement `t4db` exited 0 with `check_gate docket-663: ok` and `gates fix/docket-663-mac-tests: ok`. `builds/docket-663/gates.json` records the exact command and passing head. `docket check` reported `valid: true` with existing warnings. The worktree is clean.

Mac verification on the new head:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash scripts/mac/check.sh --full
```

No child agents or scratch windows. Finished round 2 command terminals: `t4cs`, `t4cw`, `t4cy`, `t4d1`, `t4db`.
