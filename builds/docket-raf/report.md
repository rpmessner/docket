# docket-raf build report — full gate blocked by base

## Changed

`docket step create` now refuses the reported opening update precondition when the step has neither actions nor `--copy`. It prints the ticket’s exact refusal and saves no record. The check runs only on creation. No change to CLI help, step records, the window, or dispatch scripts.

Branch: `fix/docket-raf-step-precondition`. Base: `29730edbf4c0191cd17c404208c147a63857b16d`. Clean HEAD: `62c5ba0ec313a43b05a8d841cfc4f9ed8f685645`.

- `a22e6b7ef5098cbd6c2ecd760211fd40c3005050` — add creation guard and regression coverage.
- `62c5ba0ec313a43b05a8d841cfc4f9ed8f685645` — fix disallowed `std::fs::write` in the legacy fixture identified by the first gate.

## Evidence

- **RED:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --locked -p docket-core --lib creation_refuses_a_hidden_update_precondition` failed before the guard: `called Result::unwrap_err() on an Ok value: OwnerStep`. The two passing examples had already been accepted in the same test.
- **GREEN:** The same command passed with the guard. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --locked -p docket-core --lib repository::store::steps` passed all 9 tests after the fixture fix. Coverage includes `--copy`, an update clause later in the text, and withdrawal of a legacy step that would now be refused on creation.
- **CLI replay:** The installed CLI accepted and listed the exact incident instruction in a scratch repo. The worktree’s `target/debug/docket`, built with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo build --locked -p docket-cli --no-default-features`, returned 2 with the exact refusal. `step list --json` was empty after refusal. The plain Filters step and the corrected Mac step with `--action`/`--run`/`--expect` both saved; the store then held exactly two records.
- `docket check` in the main checkout returned `valid: true` (existing ticket warnings only).

## Review notes

- **Standards:** No open findings. The first gate flagged the legacy fixture’s use of `std::fs::write`. The follow-up uses `File::create_new` and `write_all`; formatting, clippy, and the focused tests passed on the final revision. The existing state machine is unchanged.
- **Spec:** No findings. The guard covers the incident and the stated opening-clause forms without searching later sentences. The dispatch wrappers call `step create` (verified in source); they were not invoked on the real repo.
- **Risk:** No findings requiring changes. The guard runs before publication and isn’t called by the read or transition paths. The CLI probe verified no record on refusal (level 5); the legacy fixture verified read and withdrawal (level 4). This is a narrow phrasing check, not general language parsing.

## Final gate and remaining work

Exact command, used on both commits (one gate, listed below):

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-raf --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

First run (`t68v`) stopped on the fixture clippy error; see `gate-fail-1.log`. Final run (`t695`) on `62c5ba0ec313a43b05a8d841cfc4f9ed8f685645` passed fmt and clippy. The core unit suite passed (240 passed, 7 ignored). The workspace test command then stopped on the known base failure `tests::host_protocol_stays_in_forge`, pointing to `crates/docket-core/src/slots/reading/collision_model.rs:341`. The gate exited 101 (`closeout.py` exited 1). See `gate-fail-2.log`. Later gate checks did not run; there is no passing HEAD receipt. The coordinator needs to re-gate after the base fix from docket-p9m.19.9. No base fixes attempted.

No child pi sessions or previews. Command terminals `t68g`, `t68k`, `t68p`, `t68v`, and `t695` all exited.
