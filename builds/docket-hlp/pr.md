## Summary

Tickets: docket-hlp

The gate no longer fails at random on picture tests. On 2026-12-15 five publish gates failed and then passed on a rerun with no change.

**Cause.** Design-question and pull-request pictures load through six slots shared by the whole process. In a test run, every test shares those six. A test draws its window and checks it while its own pictures are still queued behind another test's, so a Pick button or a Retry control is "missing". It showed with three tests at a time (the publish gate) more than with two (the builds' gate).

```diff
 crates/docket-window/src/pulls/images/queue.rs
   the real window: six picture slots shared by cards and pull requests   (unchanged)
-  tests: the same six slots, shared by every test running at once
+  tests: six slots per test thread; a slot returns to the pool it came from
+  new test: fill six slots, a seventh waits, another thread gets one at once, release unblocks the seventh
```

No assertion, timeout, retry or gate setting changed, and nothing the window does.

## Evidence

Nothing to try: tests only.


Captured: 289473d5d06b29f04be24cf1aa9b6b5695aa513b 2fdd8a74407641326ce2374970c761e8adc9e93f

- **Before:** on a branch without the fix, under competing load at three tests at a time: 1 of 1 run failed, with 19 distinct picture-test failures. The same 12 to 19 names appear in two kept publish logs.
- **After**, under the same competing load:

| Tests at a time | Runs | Result |
| --- | --- | --- |
| 2, whole window suite (562 tests) | 20 | 20 passed |
| 2, the 19 picture tests and 2 queue tests | 20 | 20 passed |
| 3, same 21 | 20 | 20 passed |
| 4, same 21 | 20 | 20 passed |

- The new test failed on the shared pool (another thread could not get a slot) and passes with the fix.
- `scripts/gate.sh` exited 0, and again at three tests at a time for this publish.

**Not verified:** the three earlier failed publish logs were not kept, so they are attributed to this cause by pattern, not by name. A test that deliberately runs two windows on one thread would still share slots.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

The window's own slot pool is the same code path with the same limit; its priority and cancellation test still runs against it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
