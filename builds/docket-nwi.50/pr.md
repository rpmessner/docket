## Summary

Tickets: docket-nwi.50
Design: None: nothing a user sees changes.

A gate can tell its caller when it starts waiting for a machine slot and when it gets one, so dispatch (skills sk-xr6.82) can start a gate's time limit only on admission. On 2026-12-21 a gate spent its whole 3,300 s in the queue and timed out without running a check.

This touches protected files: `scripts/gate_slot.py` and `scripts/test_gate_slot.py`. Approving this pull request approves them.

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

The gate (`scripts/gate.sh`) passes at 46967545.

## Merge Danger

**Door:** two-way

**Blast Radius:** gate-wrapper

Without `HOUSE_GATE_ADMISSION_FD` the output is byte-identical to today. FIFO admission, slot count, load threshold and exit codes are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
