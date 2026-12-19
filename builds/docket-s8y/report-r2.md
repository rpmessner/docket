# Report: docket-s8y, round 2 (sandboxed hover capture)

Update: integration tip moved to a54f77f3, then eef7354c. Merged origin/feat/docket-dnc.37.3-split-desk
(merge commits 0a49b3bf, then 668de95f; both clean). Gate re-run at 668de95f: passed.


Status: PARTIAL. The hover captures were not produced because the guard refused the launch again.

## Summary
- Started a fresh headless sway (HEADLESS-1, 1400x900) on its own runtime dir, `/tmp/s8y-sway/run`, with its own
  HOME, XDG_CONFIG_HOME, XDG_STATE_HOME, XDG_DATA_HOME and XDG_CACHE_HOME under `/tmp/s8y-sway`. Working.
- Made-up repo at `/tmp/s8y-sway/demo` (validates with `docket check`): demo-1 is an epic with two closed
  tasks (Finished card), demo-2 and demo-3 are open epics. Config at `/tmp/s8y-sway/config/docket/config.toml`
  points only at that repo.
- Launching `docket ui` in that session was refused, as the owner's approval (docket-q-45fd62d5fb152bd0, A)
  allowed. Exact command and refusal:

      swaymsg "exec env XDG_RUNTIME_DIR=/tmp/s8y-sway/run XDG_CONFIG_HOME=/tmp/s8y-sway/config XDG_DATA_HOME=/tmp/s8y-sway/data XDG_STATE_HOME=/tmp/s8y-sway/state XDG_CACHE_HOME=/tmp/s8y-sway/cache HOME=/tmp/s8y-sway/home WAYLAND_DISPLAY=wayland-1 ~/dev/utils/hoverreflow/target/debug/docket ui > /tmp/s8y-sway/ui.log 2>&1"

      BLOCKED: Owner action or unclear target: ask the owner through a docket question.

  The same refusal happened in round 1 with the same command shape. I did not route around it. No pointer input
  and no grim capture were attempted.
- Stopped my own sway with `swaymsg exit`. Nothing of mine is left running. A `sway -c /dev/null` process belongs to
  another session and was not touched.

## Not done
- Befores at the integration tip (cb517707) and afters at head (3eb971e7): not captured.
- Hover captures of the Finished card and a timeline row, rest and hovered: not captured.
- `Captured: <tip SHA> <head SHA>` line: omitted, since no captures exist.
- Remaining work: the owner or coordinator needs to name a launch form the guard accepts, or confirm the
  refusal is a guard bug. Then: pointer via `swaymsg seat - cursor set X Y`, grim `-o HEADLESS-1`, befores from a
  worktree at cb517707, afters at 3eb971e7.

## Review
- No code changed this round. Standards and Spec as in report.md (round 3): fmt and clippy clean, bounds tests cover
  the six kinds, round-1 and round-2 changes unchanged.
- Risk: none new.

## Commits
- 0a49b3bf merge of origin/feat/docket-dnc.37.3-split-desk (tip a54f77f3).
- 668de95f merge of origin/feat/docket-dnc.37.3-split-desk (tip eef7354c).

## Final gate
`flock .../gate.lock timeout 3600 .../closeout.py gate docket-s8y --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
Result: `check_gate docket-s8y: ok`, `gates fix/docket-s8y-hover-reflow: ok`, EXIT 0, at 668de95f (after the merge).

## Try it
No preview. Native window. No terminals or child sessions were started.
