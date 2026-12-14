## Summary

A `gh` failure that has already finished is reported as what it was, even when the machine was too busy to read it in time. Before, the reader checked the clock first: past the 12 s deadline it reported `GitHub timed out` without looking at output that was already waiting, so a sign-in failure could show as a timeout.

```diff
 crates/docket-platform/src/checkout.rs   reading a child's pipes
-  remaining = deadline - elapsed          (past the deadline: TimedOut, queued output never read)
+  remaining = max(deadline - elapsed, 0)  (zero wait still takes what is already queued)
+  a pipe with nothing queued and a live writer still times out at exactly the deadline
```

The 12 s budget, the messages, and killing a child that has not exited are unchanged.

## Evidence

Nothing for the owner to try: it only shows under heavy load.

- **Before** (no load needed: output queued, clock set to 13 s against a 12 s budget): `queued_pipe_result_survives_an_expired_deadline ... FAILED`, `completed stderr: Kind(TimedOut)`.
  **After:** it returns the queued `sign in` text; `pending_pipe_times_out_at_the_deadline` still gives `TimedOut` at 12 s. Neither test sleeps or measures time.
- The window test from docket-gsm had a fixture that could now finish before a zero-budget read; its timeout stub now keeps its pipes open until killed.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

**Not verified:**
- `crates/docket-cli/tests/graph.rs:200-213` still asserts a two-second wall-clock bound around a fake `hc`. Making it deterministic needs a clock seam in `docket-core`, outside this ticket; left as it is.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Every `git` and `gh` call the window makes goes through this reader. The change only affects the moment after the deadline has passed.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
