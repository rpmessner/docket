## Summary

Tickets: docket-n36
Design: None: nothing a user sees changes.

A test stops reading whatever questions are in the real docket checkout.

```diff
 revision_probe.rs  silent_window_adds_at_most_the_probe_bound
-  docket ready runs in the test's inherited cwd → finds the real checkout's .git/docket/questions
+  the test creates its own repo (git init, tickets/, docket.toml) in its sandbox
+  docket ready runs with current_dir = that repo
```

The probe behaviour and its 1000 ms bound are unchanged. It's the only test in the file.

## Evidence

- **Why it failed:** nwi.21's gate failed this test on an older base, because the real checkout held review questions that the older binary couldn't read.
- **Why it can't recur:** the command's working directory is now a repo the test creates, and the sandbox already sets HOME and XDG folders to the test's temp dir, so docket can't discover the real checkout.
- **Not verified:** the brief also asked for runs against a deliberately broken store in a second repo. The guard refused writing scratch question files, so that check wasn't done, and I accepted the argument above instead.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** one test

🤖 Generated with [Claude Code](https://claude.com/claude-code)
