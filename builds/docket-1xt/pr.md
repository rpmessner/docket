## Summary

Tickets: docket-1xt
Design: None: nothing a user sees changes.

docket-platform's tests no longer fail with "Text file busy" when they run a fake program they just wrote.

```diff
 write a fake executable for a test (op, curl, gh, git)
-  test process writes it, closes it, runs it
-    (a parallel test's fork can still hold the write handle until it execs: ETXTBSY)
+  a child shell writes it in a private directory next to its destination, then exits
+  set mode 0700, rename it into place, run it
```

This is the same ordering as docket-hkf (#279). It's shared in `crates/docket-platform/src/executable_fixture.rs` and used by the `op`, `https` and `checkout` tests. Script bodies, assertions, deadlines and production code are unchanged. No retries, sleeps or ignored tests.

## Evidence

50 rounds per profile, five `op::tests` per round, at `RUST_TEST_THREADS=3`:

| Profile | Before (09095a45) | After (1131af9a) |
| --- | ---: | ---: |
| dev | 2/50 failed | 0/50 |
| release | 6/50 failed | 0/50 |

- **Every failure before** was `a_slow_op_times_out_at_the_deadline` getting `ExecutableFileBusy` instead of `TimedOut`.
- **The mechanism:** a fork probe confirmed it: `parent closed and renamed; fork still holds writer: Text file busy`.
- **Suite:** the docket-platform suite passes, 49 unit and 3 integration tests.
- **Gate:** `scripts/gate.sh` passes at 1131af9a.
- **Not run:** macOS.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

Test helpers only. Other crates write fake programs the same way and are left as they are: `docket-cli/tests/jev.rs`, `docket-window/src/pulls/tests.rs` and `docket-core/src/owner_ops/tests.rs`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
