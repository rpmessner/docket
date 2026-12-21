# docket-a5b build report

## Changes

- `crates/docket-window/src/pulls/images.rs`: `sixteen_pictures` polls the real loader before pumping GPUI's test executor. It checks that the first batch can start more than one download without waiting for a prior result. It still checks that all 16 pictures load and that aging the pinned disk cache causes no additional fetches.
- `crates/docket-window/src/input_tests/list_header.rs`: the legend click must produce exactly one new `Click { hit: None }`. The test ignores non-click records and keeps all layout and search hint checks.
- Only test code changed.

## Evidence

| Check | Result |
| --- | --- |
| Original picture test, parallel `cargo test -p docket-window --locked` plus CPU contention | Passed 15 runs without an induced pause. Suspending the focused test process for 4.2 s after its first fake `gh` fetch began reproduced `serial loading: 5.967650227s`. The loader was unchanged. |
| Original List header test under parallel load | Failed the last-record assertion. The journal contained the expected `click` with `hit: null`, followed by `frame` records of 205 ms and 332 ms. |
| Deliberate serial loader | Changed `PARALLEL` from six to one. The new test exited 101 with `serial loading: 1 download in flight`. Restored the mutation. |
| Deliberate missing hint | Removed the hint element from `list/view.rs`. The new test exited 101 with `missing List search hint`. Restored the mutation. |
| Final tests under parallel load | Both passed **20 consecutive runs**. The 969-test window suite ran alongside all 40 focused test processes. The load run used two CPUs, five CPU workers, and `nice -n 19` for the tests. |

The mutation probes used `cargo test -p docket-window --locked <fully-qualified-test> -- --exact`. The final stress script, `target/a5b-load.py` in the build worktree, ran both exact tests against the warm test executable while another `nice -n 19 cargo test -p docket-window --locked` ran with three test threads. One preliminary stress run timed out waiting for its constrained Cargo compile. Prebuilding the executable separated compilation from the measured runs. See terminal `t51f` for all 40 outcomes and `t514` for the mutation failures.

## Review notes

Reviewed against `40833877aa09603d4933ec455ff2bb578aa23583` in Standards, Spec, then Risk order.

- Standards: Clippy rejected a wildcard enum match on the first gate. Replaced it with a `let ... else` that selects `Detail::Click` and reran Clippy and the stress check. No open findings.
- Spec: Both tests retain the checks the ticket calls for. The diff contains no product logic or changes to other tests. Browser and visual verification are outside scope.
- Risk: The image test checks concurrent admission of real loader jobs, not OS thread timing. The List test uses only new clicks from its own journal. The mutation failures and parallel runs verify both checks. No production concurrency, storage, or wire format changes.

## Commits and final gate

- `7ad6b4c104fcb85c44963f14e08ea6a4033b8690`: replace both timing-sensitive assertions.
- `24c0ee539a26e7fa6918a06b8237a2a2a85cfba9`: fix the List test's Clippy finding.

The cached integration tip still matched the brief's base. The worktree was clean after the gate. The gate receipt at `builds/docket-a5b/gates.json` records exit 0 at `24c0ee539a26e7fa6918a06b8237a2a2a85cfba9`. The single gate command was `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. From the ticket checkout, the wrapper was:

```sh
timeout 6000 python3 "$HOME/.agents/skills/dispatch/scripts/closeout.py" gate docket-a5b --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-a5b: ok
gates fix/docket-a5b-load-flakes: ok
```

`docket check` returned `valid: true` with existing repo warnings. No remaining build work. Publication is with the coordinator.

No child agents or scratch windows were started. Finished command terminals: `t50p`, `t50x`, `t50z`, `t510`, `t513`, `t514`, `t517`, `t518`, `t51b`, `t51f`, `t51j`.
