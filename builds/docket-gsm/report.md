# docket-gsm — fixture deadlines

Commit `5611d1b30ea4c915507e5f6a7df225cf32ea5267` on `fix/docket-gsm-gh-timing-test`. Only `crates/docket-window/src/pulls/tests.rs` changed. The pre-existing worktree change to `tickets/docket-gsm.md` was left unstaged. Main checkout ticket in progress; coordinator owns close-out. No owner try-it needed. No scratch terminals or windows.

## Evidence

With the old shared budget changed from 300 ms to zero, the focused test failed without load at `pulls/tests.rs:338:9`:

```text
assertion `left == right` failed
  left: Some("GitHub timed out")
 right: Some("Sign in with gh auth login")
```

The fixture now injects the two endpoints through `fetch`'s existing timeout argument. `Duration::MAX` leaves the finite shell responses free to complete; `Duration::ZERO` exercises expiry on the same exit-4 stub. Removed the sleeping stub. The neighbouring ticket-source test also uses the open deadline instead of two seconds.

- Scratch FIFO held the sign-in stub for 3.0001 s before release: passed in 3.02 s.
- Mutating `fetch` to ignore the deadline failed at line 345 (sign-in instead of timeout). Returning `private` instead of the redacted message failed at line 340. Both mutations and FIFO removed.
- Final focused run: 9 passed. Main checkout `docket check`: valid, no errors.

## Standards

Reviewed `ef4412100a67f01591d664a8adebcd3f123a2ff4...HEAD`. No findings. Uses existing fixture and runner; no new sleeps, lint exceptions or production changes.

## Spec

No findings. Both ticket criteria verified above. The isolated PATH contains only the test stub. No real gh or network needed.

## Risk

No findings in the diff. Open-ended cases require terminating fixture scripts; all are finite shell built-ins. The expired case runs last. No changes to production concurrency, APIs, persistence, wire formats or config. Ready; zero findings on all axes.

## Follow-up outside scope

Production can mask a completed sign-in failure if the reader is descheduled beyond 12 s. `crates/docket-platform/src/checkout.rs:75-77` checks elapsed time before receiving even queued pipe results; once expired, `TimedOut` wins before exit status is inspected. This is a shared platform issue, not safe to fix in the allowed window directory. Recommend a separate platform ticket covering queued results vs genuinely pending pipes while preserving the hard deadline. No production change here.

Other timing exposure: `crates/docket-cli/tests/graph.rs:200-213` asserts a two-second elapsed bound around a fake hc. `pulls/images.rs:272` and window input tests also use the gh stub through production paths, not the short explicit budgets in this file.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full local log: `/tmp/tmp.sLe95PREBI`.

```text
test pulls::tests::first_source_with_open_local_tickets_wins ... ok
test pulls::tests::gh_failures_are_bounded_and_redacted ... ok
test result: ok. 298 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.22s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (496 tests, 0 expectations)
Ran 10 tests in 0.270s
OK
```
