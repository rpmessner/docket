# docket-nwi.42 build report

Docket now expands `~/` and bare `~` when it reads `Worktree`, `Brief`, and `Report` in `loop.md`. The coordinator lookup and collision scan use the same reader. Absolute paths, other relative paths, and `~user/` stay as written. If the platform cannot resolve an absolute home path, Docket keeps the original value. It does not rewrite `loop.md`. `Reviewed` and runner result lines remain unparsed history, not path fields Docket uses.

## Evidence

- On the baseline, the notices test routed the `~/x` build to the repo coordinator `t2` instead of the launcher `t1`. The collision test found no claim for the home-relative worktree. Both absolute-path controls reached the expected result. The reader test returned literal `~/x` instead of its full path.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 600 /usr/sbin/mise exec -- cargo test -p docket-core --lib --locked -- a_home_relative doc::loop_record`: 13 passed. The collision fixture uses a real Git worktree on a branch with no ticket name, so the changed file cannot be attributed without the loop record. Tests also check bare `~`, unsupported tilde forms, unchanged loop bytes, and the no-home fallback using the platform adapter's identity result.
- `docket check` in the main checkout: valid, no errors. The existing ticket warnings remain. No live Herdr or browser check was required; routing was tested with a recorded terminal snapshot. The no-home case did not change the real process environment.

## Commits and final gate

- `68d7bfa43e49c8f0aad135339f66935a75db564e` expands loop paths and adds regressions.
- `529a2b1ce4f9263b831d02a70f209a37e9e8c5e1` fixes test fixtures rejected by Clippy on the first gate that ran. The gate passed at this HEAD, and the worktree is clean.

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.42 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The only recorded gate command was `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. `builds/docket-nwi.42/gates.json` records exit 0 and the exact HEAD above. The terminal exited 0 and printed:

```text
check_gate docket-nwi.42: ok
gates fix/docket-nwi.42-tilde-paths: ok
```

## Review notes

Reviewed against `55b1b39a69c76835d2183edd9acc6d1a406de80d`.

- **Standards:** Fixed the fixture lint failures with the platform atomic writer and typed terminal deserialization. No open findings. The production change is confined to the loop reader.
- **Spec:** No open findings. Tests cover notice routing, collision attribution, full paths, bare `~`, unsupported forms, and missing home. Dispatch's writer is outside this ticket.
- **Risk:** No open findings. The JSON field names and string types stay the same; only the three supported path values can change. The reader tests verify those values and compare the file bytes before and after. Dispatch already accepts absolute strings for these fields. No live dispatch run was performed.

No remaining build work. No child agents or previews. Herdr command terminals for coordinator retirement: `t5ys`, `t5yv`, `t5yw`, `t5yx`, `t5yy`, `t5z2`, `t5z4` (stopped while queued at the coordinator's request), `t60s`, `t616`, `t617`, `t618`.
