# docket-p9m.19.11: Keep the claim after a late launch failure

Commit: `defc1f74ba8616c36b5bc89222fb22a066336c24` on `fix/docket-p9m.19.11-late-fail`. Reviewed against `a515236565aa4e19d0a5eee2fd3be231c02a3e42`. Worktree clean. Nothing pushed.

## What changed

`docket slot launch-failed` now refuses a matching launch if a ticket worktree is dirty or no longer at its base. The error names the blocking worktree. A clean checkout at its base still returns an unused launch to Waiting. If the worktree roster or target cannot be verified, the launch stays unresolved.

I chose the worktree guard rather than re-reading Git under the lock for grants. The guard uses checkout evidence from the existing Git read, with no new Git subprocesses. The refusal keeps the redeemed claim in the journal, so a capacity reader with pre-edit Git evidence cannot grant the same path. The lifecycle and wire format are unchanged.

The formal check now requires exclusion and reaches both an accepted no-start and a refused late failure. The stale-reader search covers 114,549 states and 758,668 steps. Gap 2 is no longer in the collision skill's known-gaps list.

## Evidence

- **Red:** The release `a_late_launch_failure_needs_fresh_evidence` test found the original 13-step overlap: `LaunchFailed docket-2 #10` cleared the claim, then a reader with older Git evidence granted docket-1. On the same baseline, the CLI regression failed because it got exit 0 and `state: waiting` for an edited worktree. The untouched-worktree control passed on the baseline.
- **Green:** `cargo test --offline --locked -p docket-cli --no-default-features --test slots` passed all 60 tests. The new CLI cases checked an untracked edit, a committed edit, and an untouched worktree. The targeted release model passed for both fresh and stale readers. Focused Clippy passed with warnings denied.
- **Seeded checks:** The documented mutations produced overlapping grants after one read, a dropped stopped-build claim after seven steps, and a stale grant ID redeemed after eight steps. All three mutations were restored. The first seed exposed that the no-merge-audited assertion could mask a short counterexample; the model now prints the property failure first without weakening either assertion.
- `docket check` in the main checkout returned `valid: true`, with no errors and unrelated ticket warnings.

## Review notes

- **Standards:** Ready. Kept lifecycle transitions in the existing machine and the guard in the pure read. Fixed formatting and Clippy findings before commit. No protected files or lint exceptions changed.
- **Spec:** Ready. Fresh and older readers both retain exclusion after a late failure. The CLI names the worktree, and a genuinely untouched worktree still frees its slot. Grant order and record-only behavior are unchanged in the CLI suite. The sibling's unknown-footprint gap is outside this ticket.
- **Risk:** Ready for the reviewed scope. Herdr and Git evidence still feed the same locked history read; no extra I/O runs under the lock. The CLI tests and model proved the safety case. A checkout already carrying unreconciled changes before a finishing attempt also blocks release under the conservative guard. The model covers new jobs on one target, not live Dispatch or cross-machine timing.

## Final gates

Ran from the ticket checkout with `closeout.py gate docket-p9m.19.11 --gate-timeout 7200`, under `timeout 7500`, in Herdr terminal `t6dy`. The terminal exited 0 and printed `gates fix/docket-p9m.19.11-late-fail: ok`. `gates.json` pins `defc1f74ba8616c36b5bc89222fb22a066336c24` and records exit 0 for both commands, in order:

```sh
env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
```

One `hc read t6dy --lines 30` was refused while the gate was running: `BLOCKED: docket-owner.py: Could not verify shell destinations or file path: CalledProcessError: Command '['shfmt', '-ln', 'zsh', '--to-json']' died with <Signals.SIGABRT: 6>.` The same read succeeded after the gate exited. No gate was restarted.

No remaining build work. No browser checks or test-agent sessions. Finished command terminals for coordinator cleanup: `t6cz`, `t6d6`, `t6df`, `t6dg`, `t6dm`, `t6dp`, `t6dq`, `t6dt`, `t6dv`, `t6dw`, `t6dx`, `t6dy`.
