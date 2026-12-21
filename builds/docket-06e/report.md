## Summary

An idle coordinator can receive a ready notice. If it starts working between Docket checking its status and sending the line, Herdr can refuse the send; Docket retries a second later unless it already sees the build. That explains how a notice can arrive late or never be needed, so I added three tests and left production code unchanged.

## Evidence

- `crates/docket-window/src/input_tests/wake.rs`: the route’s coordinator files a short chore. The window consumes its filer hint without sending a decision prompt. Three simulated minutes later, owner approval still leads to an attempted ready notice after the confirming refresh. The filer filter runs only on `NewTickets`, not `Ready`.
- `filing_terminal_idle`: one `--if idle` send, no duplicate after resuming. `filing_terminal_resumes_during_send`: simulated status mismatch (exit 10), no retry at 900 ms, one `--if working` delivery by 1.1 s. `filing_terminal_builds_before_retry`: same refusal, then a visible build and no retry. `claimed_before_settling` also shows a build can preempt the first attempt.
- No timed startup window: `Shell::install` uses `self.model.is_none()` and `Entry::new` requires both startup and catch-up for a baseline. A later route change clears old receipts; `catch_up_once` confirms one delivery.
- Commits `c9c7a1e`, `12b59a1`. Integration ref already merged at `6b84d25`. Worktree clean. `docket check`: valid, existing ticket warnings. `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0: window 588 passed, 0 failed; text guard ok (980 tests, 0 expectations); Python 10 + 3 OK.

## Merge Danger

**Door:** two-way. **Blast Radius:** tests. No product or visual change to try.

## Review notes

- Standards: fixed the first gate’s disallowed `fs::write` with exclusive scratch-file creation. No open findings.
- Spec: all three cases pass against unchanged production code; existing suppression tests pass. No open findings.
- Risk: the recording hc uses per-test temporary directories and a simulated clock. No persistence, wire, API or live terminal changes. No scratch terminals started.
- **Not verified:** the actual send and build ordering in the two historical skills incidents. The tests reproduce the mechanism, not proof of those exact events. No remaining implementation work.
