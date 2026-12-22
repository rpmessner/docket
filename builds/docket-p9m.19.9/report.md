# Build report: docket-p9m.19.9

## What changed

- `crates/docket-core/src/slots/reading/collision_model.rs` now builds synthetic pull URLs through a test-only helper in `crates/docket-core/src/forge.rs` that calls `Repo::pull`. The forge boundary test and its allowlist were not changed.
- The first full gate found a second failure already on the base: the text guard rejected the collision model's seven `#[ignore]` attributes. With the coordinator's scope approval, those seven searches now return early unless `DOCKET_COLLISION_EXHAUSTIVE=1`. `.agents/skills/verify-collisions/verify-collisions.sh` sets the variable, and its `SKILL.md` documents it. The smallest search still runs unconditionally. No changes to the searches, bounds, pinned counts, text guard, or production code.

## Evidence

- Red on `29730edbf4c0191cd17c404208c147a63857b16d`: the boundary test exited 101 and named `collision_model.rs:341` as the only violation (`t63x`). The same check passed after the URL change (`t63y`, 1 passed) and again on the final HEAD.
- The first full gate stopped at `text guard violated: crates/docket-core/src/slots/reading/collision_model.rs: ignored test`; all seven attributes were present on the base. See `gate-fail-1.log` in this build directory. After the opt-in change, `python3 scripts/guard_text.py` reported `text guard ok (2048 tests, 0 expectations)`.
- With `DOCKET_COLLISION_EXHAUSTIVE` unset, the focused debug test run (`t653`) printed only the smallest search's counts: 2,879 states and 13,525 steps. The release verifier passed all eight cases with their unchanged pinned counts on final HEAD.
- `docket check` reported `valid: true`, with existing warnings for unrelated tickets.

## Final gate

Passing HEAD: `ebddb2cd893327d0872c26f22de9c78c5a506ab6`. The gate ran from the main checkout through `closeout.py`, which ran these commands in the build worktree in this order, each with exit 0:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-core --test forge_boundary
env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
```

Wrapper: `timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.9 --gate-timeout 7200`, with the three repeated `--gate` arguments above. Terminal `t655` exited 0:

```text
check_gate docket-p9m.19.9: ok
gates fix/docket-p9m.19.9-forge-host: ok
```

Receipt: `builds/docket-p9m.19.9/gates.json` in the main checkout. Build worktree is clean.

## Review notes

- **Standards — Ready, no findings.** The fixture delegates to `Repo::pull`; the helper is test-only, with no lint suppression or guard changes. The release entry point and its documentation agree on the opt-in value.
- **Spec — Ready, no findings.** The boundary failure went red/green. The coordinator-approved follow-up keeps the smallest search unconditional and all seven longer searches in the verifier, with unchanged search assertions and counts.
- **Risk — Ready, no findings.** The new environment variable is read only in the test module and set only in the verifier's process. The default debug run exercised the small search; the release verifier and full gate passed on the recorded HEAD. Production behavior and wire formats were not changed.
- **Not verified:** The optional-to-this-brief seeded-bug experiments were not run; they require disposable mutations to `slots/reading.rs` outside this build's approved scope. No browser check or fresh test-agent sessions were required. All command terminals (`t63x`, `t63y`, `t63z`, `t653`, `t655`) exited.

## Commits and remaining work

- `8bb27d96f0c0b3f660aa2332e95bcc0cb89ec7f7` — Keep collision fixture pull URLs inside forge
- `ebddb2cd893327d0872c26f22de9c78c5a506ab6` — Opt in to exhaustive collision searches in the verifier

No build work remains. Publication and ticket close-out belong to the coordinator; nothing was pushed.
