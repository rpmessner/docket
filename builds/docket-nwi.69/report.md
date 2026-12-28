# Build report: docket-nwi.69

## What changed

`scripts/test_collision_report.py` disables automatic Git maintenance in the temporary fixture (`maintenance.auto=false`, `gc.auto=0`). Both trial-merge tests use the same snapshot helper, which excludes `*.lock` and still compares the rest of `.git/objects`. The collision report itself is unchanged.

Commit: `7c5c72c22b626d335a6f724e8d6982b5413739d9`. The worktree is clean.

## Evidence

- The original gate log (`~/dev/utils/docket/builds/docket-n0r.16/gate-fail-1.log`) shows that only `.git/objects/maintenance.lock` disappeared. With the old snapshot logic, the new lock test failed on both addition and removal. The new real-object test passed: `git hash-object -w` changed the snapshot, which contained the exact loose-object path. Red output: `/var/tmp/docket-nwi.69-lock-flake/red.log`.
- `python3 -B -m unittest discover -s scripts -p test_collision_report.py -v` passed all 14 tests, including both lock cases and the original CLI trial. Git 2.56.1 tracing showed `maintenance run --auto` absent on a fixture commit and present after re-enabling the settings for the probe.
- `python3 -B -m unittest discover -s scripts -p 'test_*.py'` passed five times in a row, 107 tests each. Terminal `t9ty` exited 0. `docket check` returned valid with no errors.

## Final gate

Ran from `~/dev/utils/docket`:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.69 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

That single recorded gate exited 0 at `7c5c72c22b626d335a6f724e8d6982b5413739d9`. Terminal `t9v6` printed `gates fix/docket-nwi.69-lock-flake: ok`. The receipt at `~/dev/utils/docket/builds/docket-nwi.69/gates.json` records all nine steps, with 4,981 seconds total including 4,056 seconds waiting for a slot. Both terminals exited; no fresh agent sessions or scratch windows were started.

## Review notes

- Standards: Ready. One test file changed. The fixture and snapshot helpers consolidate duplicate code without adding production dependencies.
- Spec: Ready. Both lock transitions and a real Git object write are covered. The two existing tests still assert that trial merges leave the repository object paths unchanged.
- Risk: Ready. The Git settings are local to the temporary fixture, confirmed by `git config --local` and the trace probe. The regression test confirms that ignoring locks does not mask a newly written object. No production or shared Git configuration changed.

No remaining build work. The lock timing was reproduced by adding and removing the lock directly, rather than relying on an intermittent background process. No browser check was needed for this test-only change.
