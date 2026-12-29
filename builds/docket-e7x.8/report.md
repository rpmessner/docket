# docket-e7x.8: Retry when the install lock is busy

Passing HEAD: `6f86e6b99fc0fde0535d703efc5efbecbcdd6440`. Merge `35b3fab7` layers the accepted e7x.4 branch at `8b093680` onto the brief’s base, `7db0b7b1`. This build’s commit changes only `scripts/updater.py`, `scripts/updater_schedule.py`, and `scripts/updater_checks.py`. Nothing was pushed or run on a Mac.

## What changed

- `Updater.run` catches `BlockingIOError` only while acquiring the install lock. It returns `Retry` without starting a build. The usual retry transition records backoff; if a build is already ready, the worker keeps it instead of discarding it without the lock.
- The scheduled poll records `waiting for the install lock` in `schedule-status.json` and sends no failed check-in. If an update is already ready, the poll records the wait in `last_error` and keeps the ready marker and its age so a fresh poll can reuse the build. The next scheduled poll tries again. Lock scope, installer behavior, and the desktop check-in format are unchanged.

## Evidence

- **Red:** `DOCKET_TEST_CLI=<compiled CLI> python3 -B scripts/updater_checks.py ScheduleRollout.test_launch_agent_retries_when_hand_install_holds_the_lock` initially exited 1 with `BlockingIOError` in `mac/install.py:install_lock`. The scratch job and lock holder are separate processes. The Linux metadata-lock and ready-build tests reproduced the same escaped exception when run against the pinned e7x.4 worker and scheduler.
- **Green:** All three regression tests pass. The scratch Mac job exits 0, records the wait, and sends or queues no failure. The Linux worker does not build during contention and reaches `Current` after release. A fresh scheduled worker reuses a staged build after release without rebuilding or changing its ready age during contention.
- The standalone updater suite passed 51 tests; script discovery passed 91 tests. `docket check` in the main checkout returned valid with unrelated ticket warnings. The worktree is clean.

Final gate from the main checkout, terminal `t6j7`:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.8 --gate-timeout 7200 \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' \
  --gate 'nice -n 19 env DOCKET_TEST_CLI="$PWD/target/debug/docket" python3 -B scripts/updater_checks.py' \
  --gate "nice -n 19 python3 -B -m unittest discover -s scripts -p 'test_*.py'"
```

Output: `check_gate docket-e7x.8: ok` and `gates fix/docket-e7x.8-install-lock: ok`. Exit 0. `gates.json` records all three commands at the passing HEAD. No child pi sessions or previews were started.

## Review notes

- **Standards:** The existing worker policy owns the retry transition. The acquisition handler leaves `Ready` unchanged and reports a deferred attempt rather than running the policy’s discard effect without the lock. No open findings.
- **Spec:** The two-process fixture covers the scheduled Mac failure and the worker tests cover recovery. No lock, installer, or UI changes in this ticket’s commit. No open findings.
- **Risk:** The contention catch surrounds lock acquisition only, so errors after acquisition still use the existing failure or rollback paths. The scheduled test checks that neither an outbound check-in nor a queued failure is created; the ready-build test confirms that a fresh poll retains the candidate across contention and resumes after release. The existing real build-failure fixture still reports a failed check-in. No open findings. Native macOS execution remains for the Mac checks session.

## Mac checks session

From an isolated Mac checkout at the final HEAD, run the following with the CLI built by `scripts/mac/check.sh` (or by `cargo build --locked -p docket-cli --no-default-features --target-dir target/cli`):

```sh
DOCKET_TEST_CLI="$PWD/target/cli/debug/docket" python3 -B scripts/updater_checks.py \
  ScheduleRollout.test_launch_agent_retries_when_hand_install_holds_the_lock \
  ScheduleRollout.test_busy_install_lock_preserves_the_ready_build_for_the_next_poll
```

Expect two tests to pass. The first runs the scratch LaunchAgent’s command under its default PATH while another process holds the real installer lock. The second confirms the next poll can reuse the staged build after release. Do not start or edit the owner’s live LaunchAgent.
