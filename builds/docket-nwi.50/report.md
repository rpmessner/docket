## Changed

`scripts/gate_slot.py` reports admission over an optional inherited pipe. `scripts/test_gate_slot.py` checks the protocol through real child processes. FIFO admission, slot count, load threshold, check exit status, and `scripts/gate.sh` are unchanged.

Commit: `46967545bb457cd8306bc5b985848f72d7fa5e48`. Worktree clean.

## Wire shape

`HOUSE_GATE_ADMISSION_FD` is the decimal number of an inherited write descriptor above stderr. Each message is written directly, with no user-space buffering:

```text
waiting\n
progress <line>\n
acquired\n
```

- `waiting` is sent just before slot acquisition starts, even when the slot is immediately available.
- Each `progress` line carries an existing gate message, including the `gate: slot … after … wait` summary. On a working pipe these messages are not sent to stderr.
- `acquired` is sent while holding the slot lock, before spawning the check. The check receives neither the descriptor nor the environment variable.
- On write failure, the gate continues and sends the current and subsequent human-readable messages to stderr without the `progress ` prefix. The `waiting` and `acquired` markers never go to stderr. If the reader is already closed at startup, the output matches a run without the variable.

## Evidence

`nice -n 19 python3 -m unittest discover -s scripts -p test_gate_slot.py` passed: 15 tests.

| Test | Red or baseline | Green |
| --- | --- | --- |
| `test_reports_queue_progress_before_the_check_writes` | Base wrote the queue message to stderr, not the pipe. | Saw `waiting`, queue progress, slot summary, `acquired`, then the first check output in one pipe. |
| `test_check_does_not_inherit_admission_fd` | Before stripping the variable, the check saw a stale fd in its environment. A `close_fds=False` mutation also failed because the check received the fd. | No variable; `fstat` returned `EBADF`. |
| `test_closed_admission_reader_preserves_human_output` | The initial writer raised `BrokenPipeError` before fallback was added. The unchanged base passed by ignoring the variable. | Exact legacy queue and summary lines, no protocol markers, check output intact, exit 3. |
| `test_without_admission_fd_preserves_output_and_exit_code` | Base passed, as expected for a compatibility check. | Passed. A fixed-clock probe also compared base and HEAD byte-for-byte: stdout `b'0\n'`, stderr `b'gate: slot 1 of 1 after 0s wait\ncheck-stderr\n'`, exit 3. |

`git diff --check` passed. `docket check` returned `valid: true` with no errors; it listed unrelated claimed-ticket warnings.

## Review notes

- **Standards — ready.** No findings. The reporter is an I/O adapter; it does not change the admission state transitions. Tests exercise the subprocess boundary without a production test hook. Review limited to the changed Python files.
- **Spec — ready.** No findings. The pipe carries the agreed LF-terminated messages in order, while unset and closed-reader paths preserve human output. The Dispatch timeout policy is outside this ticket.
- **Risk — ready.** No blocking findings. At proof level 4, a closed reader preserved normal output and the check's nonzero exit status; the fd leak mutation proved the child isolation test catches a leaked pipe. The caller must drain the pipe while it stays open, as with other blocking pipe writers. The sk-xr6.82 consumer was not exercised here; this build verified the producer contract with a real pipe.

No remaining work in this ticket's scope. No test-agent terminals or preview windows were started.

## Final gate

From the main checkout, ran the brief's command once after the commit in Herdr terminal `t765`:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.50 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exit 0. The full recorded command list is the single `--gate` argument above. `builds/docket-nwi.50/gates.json` records that command with exit 0 at HEAD `46967545bb457cd8306bc5b985848f72d7fa5e48`.

```text
check_gate docket-nwi.50: ok
gates feat/docket-nwi.50-gate-admission-fd: ok
```
