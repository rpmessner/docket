# docket-ahd report: undo dry-run independent of live agent processes

Status: complete. Branch `fix/docket-ahd-hermetic-agent-user` in `~/dev/utils/agentusertest`, HEAD `4f388337`.

## What changed

- Commit `5778a799` `test(docket-ahd): make undo dry-run independent of live agent processes`, touching only `scripts/test_agent_user.py`:
  - Removed `test_undo_dry_run_makes_no_changes_and_cli_refuses_non_root_apply`. It ran `agent-user-undo` as a subprocess, which uses `LiveSystem`, so it read the real `agent` user's processes.
  - Added `test_undo_dry_run_proceeds_when_stub_reports_no_agent_processes`: `run_undo(apply=False)` with a stub reporting no processes. Asserts dry-run header, planned `userdel --remove agent`, no commands run, manifest kept.
  - Added `test_undo_dry_run_refuses_when_stub_reports_agent_processes`: same with a stub process owned by the agent uid. Asserts `ValueError` and no commands run.
  - Renamed the CLI check to `test_undo_cli_refuses_non_root_apply`. It keeps only the non-root `--apply` refusal, which exits in `main()` before any process read.
- Merge commits (local only, no push): `5b7ffc16` merged `origin/feat/docket-dnc.37.3-split-desk` at `a54f77f3` (PR #389), then `4f388337` merged the tip at `eef7354c` (PR #390). Both were clean merges, with no conflicts in this worktree.

## Deviation from the brief (please confirm)

The brief asks for "an injectable process lister" in `scripts/agent_user.py`. The seam already exists: `System.processes()` in the `System` protocol, which `plan_undo` and `run_undo` call, with `LiveSystem` as the default and `FakeSystem` in tests. I did not add a second parameter, because it would duplicate that seam. The only defect was the CLI test bypassing it. If you want a separate `processes=` parameter anyway, say so and I will add it.

## Evidence

- Reproduction of the defect before the fix: with `LiveSystem.processes` reporting a process owned by uid 954 (the real `agent` uid), calling the `agent-user-undo` CLI's `main()` in-process returned exit 2 with `error: refusing undo while agent has running processes: herdr-core(555)`. The old CLI dry-run test expected exit 0, so it failed whenever the real agent user had processes. The real `agent` user had no processes at the time (`ps -u agent` empty), so the suite passed. No processes were created as the agent user.
- Focused: `python3 -m unittest test_agent_user.UndoTests -v` → 10 tests OK.
- Module: `python3 -m unittest test_agent_user` → 34 tests OK (run at HEAD `4f388337`).
- Final gate (under `gate.lock`, run from `~/dev/utils/docket`):
  `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-ahd --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
  Output: `check_gate docket-ahd: ok` / `gates fix/docket-ahd-hermetic-agent-user: ok`, exit 0, at HEAD `4f388337`. Closeout prints only this summary, not `gate.sh` output. Log at `/tmp/docket-ahd-gate.log`.
  The earlier gate run at `5b7ffc16` also passed; it was superseded by the merge to `eef7354c`.

## Review notes

- Standards: the test follows the file's unittest style and uses existing `FakeSystem`, `RecordingRunner` and `_write_manifest` helpers. No production code changed. Clean.
- Spec: the brief's goal (undo dry-run independent of live agent processes) is met. The two stub tests match the requested pair. Deviation above on the lister.
- Risk: test-only change; no persistence, wire format, public API, shared config or concurrency touched. The undo refusal logic is unchanged. Merged branches bring in unrelated docket changes (window, pull rules), which the gate covers.
- Critical/Important findings: none open.
- Unverified: I did not run the gate's Rust/cargo steps directly; I relied on closeout's `ok` for them, and its output does not show per-step results.

## Remaining work

None in this worktree, apart from the lister question above.

## Processes and sessions

No child agents, no `hc run` terminals, no `hc kill` needed. No devserve or walkthrough (no user-facing change). No tickets were changed.

## Commit SHAs

- `5778a799` test change
- `5b7ffc16`, `4f388337` merges (local only)
- HEAD `4f388337`
