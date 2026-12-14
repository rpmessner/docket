# docket-qki — queued checkout output

Commit `741ea0b95e20a2f3f758b50e60e4a66fd99a0a58` on `fix/docket-qki-drain-before-timeout`. Integration merge returned `Already up to date.` The pre-existing untracked ticket in the worktree was left alone. Main checkout ticket in progress; coordinator owns closure. No owner try-it needed. No scratch terminals or windows.

## Reproduction and evidence

`nice -n 19 env CARGO_BUILD_JOBS=4 CARGO_NET_OFFLINE=true cargo test -p docket-platform --features client --locked --lib checkout::tests` with the original checked subtraction extracted into the receiver, stderr queued, sender dropped, elapsed 13 s against a 12 s budget:

```text
test checkout::tests::queued_pipe_result_survives_an_expired_deadline ... FAILED
completed stderr: Kind(TimedOut)
test result: FAILED. 0 passed; 1 failed
```

The receiver now saturates the remaining wait at zero. Each pipe samples elapsed time against the same start. Both focused regressions passed: queued stderr returned `sign in`; an empty channel with a live sender returned `TimedOut` at exactly 12 s. Neither test sleeps or measures runtime. The window fixture also passed with exit 4 mapped to the sign-in message and a separate self-stopping shell stub mapped to timeout.

## Standards

Reviewed `b7c4fcc7fb5684e7d854cc3fe94c9cbf4dc190e4...741ea0b`. No findings. Private helper, no lint exceptions, protected files unchanged.

## Spec

No findings. Messages and 12 s budget unchanged. Left `crates/docket-cli/tests/graph.rs:200-213` intact: it launches the CLI as a separate process. `crates/docket-core/src/herdr.rs:229,483` uses its own monotonic deadline, not the checkout runner. No clock injection from this fixture; removing the bound would let a runner waiting out the entire fake sleep pass. Deterministic budget coverage would need a core seam outside scope. Existing graph test passed.

## Risk

Fixed the window fixture race: an exit-4 stub could now complete before a zero-budget read, so it cannot reliably stand for a pending pipe. The timeout stub now keeps both descriptors open until killed. The two runner tests verify zero wait distinguishes queued from pending. Child polling, kill/reap, output limits, APIs, persistence, wire formats and config unchanged. No open findings or remaining implementation work.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` with `CARGO_NET_OFFLINE=true` exited 0. Rust result lines including the repeated boundary check: 509 passed, 0 failed, 0 ignored. The sample question fixture printed missing evidence/recommendation warnings. Main checkout `docket check`: valid, no errors. Local log: `target/qki-gate.log`.

```text
test checkout::tests::pending_pipe_times_out_at_the_deadline ... ok
test checkout::tests::queued_pipe_result_survives_an_expired_deadline ... ok
test pulls::tests::gh_failures_are_bounded_and_redacted ... ok
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (511 tests, 0 expectations)
Ran 10 tests in 0.560s

OK
```
