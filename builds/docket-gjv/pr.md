## Summary

The "Text file busy" failure in the window test `wake::coordinator_controls` was already fixed by commit 971689c (docket-dnc.43), which is on the integration branch. This removes the advice that worked around it.

```diff
 docs/coordinator.md, Closing out a build, step 2
-2. Run `bash scripts/gate.sh` yourself and read the result. On a loaded machine the window tests can
-   fail with a busy executable; `RUST_TEST_THREADS=4` avoids it.
+2. Run `bash scripts/gate.sh` yourself and read the result.
```

Cause, for the record: the test copied the running `docket` binary into a private folder and executed the copy. A copy opens its destination for writing, and a process spawned by another test thread at that moment inherits that open descriptor until it execs, so the kernel still sees a writer on the file. 971689c hard-links the binary instead, so nothing ever opens it for writing.

## Evidence

- **Before** (the old copy restored temporarily, never committed): 6 of 20 suite runs failed in `coordinator_controls` with `ExecutableFileBusy`, three suites running at once, default test threads.
  **After** (the unchanged base): 20 of 20 passed before the change, and 15 of 15 completed runs passed afterwards; 0 busy errors. That last loop was stopped early by the coordinator because it overloaded the machine.
- Gate with default test threads: `scripts/gate.sh` exits 0 (run once by the build; not re-run by the coordinator for a one-line documentation change).
- Nothing to try: documentation only.

**Not verified:** under the same load a second test, `pulls::tests::gh_failures_are_bounded_and_redacted`, timed out twice in the temporary variant. It did not fail on the base; filed separately as docket-gsm.

## Merge Danger

**Door:** two-way

**Blast Radius:** none

One documentation line and ticket records.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
