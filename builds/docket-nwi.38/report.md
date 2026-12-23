# docket-nwi.38 — FIFO gate admission

## What changed

- `scripts/gate_slot.py` and `scripts/test_gate_slot.py` are the only branch changes against the updated base. Both are under the protected `scripts/` path and require owner approval. `scripts/gate.sh` is unchanged.
- Waiters sharing a lock folder register in order. A short mutex covers registration and admission, so only the queue head can take a slot, including a higher slot that opens when load drops. A waiter prints its position on its first wait and when a poll finds that its position has changed. Slot count, load threshold, command arguments, and exit codes are unchanged.
- Each queued waiter holds a private file lock. The OS releases it when the waiter exits, including on SIGKILL. Later polls do not count unlocked entries and remove those files under the mutex. A dead waiter cannot strand the queue, and no cleanup command is needed.

## Evidence

- Before the fix, `nice -n 19 env PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=scripts python3 -m unittest test_gate_slot.Command.test_waiters_run_in_arrival_order` failed with `TimeoutExpired not raised : third waiter took the free slot`. The test gave the third waiter a chance to poll while the older two were paused.
- After merging cached `origin/main` at `f8e364126ac4675e58befc9342632ba623d49a88`, `nice -n 19 env PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=scripts python3 -m unittest -v test_gate_slot` passed all 12 tests. The tests used temporary lock dirs. They cover three ordered waiters, no repeated line at a stable position, removal of killed waiters, release on killing the running slot holder, and the head taking a higher slot first.
- `git diff --check origin/main...HEAD` passed. `docket check` in the main checkout returned valid with no errors and 49 unrelated tracker warnings. The build worktree was clean after the gate.

## Commits and final gate

- Implementation: `bcf9c860cba4d51b756ad0eda59dfbde1e892977`.
- Passing HEAD after the clean merge of cached `origin/main`: `7e6188d93147a9460d86622c3eaebab5ee517c51`.
- Exact gate command list, in order: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (one command).

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.38 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Herdr terminal `t6tz` exited **0**. `builds/docket-nwi.38/gates.json` records exit 0 at the passing HEAD. `closeout.py` captures successful step output; the terminal printed:

```text
check_gate docket-nwi.38: ok
gates fix/docket-nwi.38-gate-order: ok
```

The first attempt (`t63g`, original base) got a slot after 670 seconds and passed fmt and Clippy, then failed `host_protocol_stays_in_forge` (`gate-fail-1.log`). The coordinator confirmed the failure was on main; #506 fixed it before the successful rerun. Both terminals have exited; no child sessions or previews were started.

## For the skills coordinator

`closeout.py gate` starts its execution timeout at `proc.communicate(timeout=timeout)`, before `gate_slot.py` takes a slot. The original incident exhausted all 3,300 seconds in the queue; the successful rerun also spent more than 34 minutes queued. Give admission its own wait policy and start the execution timeout on an explicit slot-acquired signal. Keep cancellation active while queued. Stream queue positions to the terminal if coordinators should see them live: the current wrapper captures stdout and stderr. No skills-repo code changed here.

## Review notes

- **Standards — ready.** The numbered lock file is the queue entry; the slot handle marks admission. There is no parallel status field or separate lifecycle to reconcile. No suppressions or unrelated edits.
- **Spec — ready.** The subprocess tests cover each admission and reporting criterion. The dispatcher timeout and output capture remain out of scope.
- **Risk — ready.** Subprocess SIGKILL tests prove that dead queued entries stop counting and a killed running wrapper frees its slot. Existing `slot-N.lock` files still enforce mutual exclusion with older checkouts. An older wrapper does not join the FIFO, so order is guaranteed only among updated wrappers. Killing the Python wrapper with SIGKILL still cannot forward a signal to its child; dispatcher process-group cleanup is unchanged. Verified on Linux, not on macOS.

No Critical or Important findings remain. No further build work is pending.
