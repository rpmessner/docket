## Summary

Tickets: docket-lqi.8

Design: None: nothing a user sees changes.

Slice G of the macOS window (M8): the interaction journal. Tests only: no fault was found in the journal writer, so this adds the missing coverage and a test-only failure hook.

```text
ui events, through the request handler
  two writers start together at the 4 MiB rotation boundary
    → reader gets the unread tail, then all 128 new records once, each writer in order
    → lock and both files are owner-only (0600)
  linked lock or segment → refused, target neither read nor changed
  journal folder read-only, removed, or out of space
    → the action still happens; events resume on the next good write
```

## Evidence

- Three new window tests; the only source change outside tests is a `#[cfg(test)]` hook that simulates a full disk from a marker file.
- `scripts/gate.sh` exited 0: 592 window tests passed.

**Not verified yet:** on a Mac. This machine cannot compile the window for macOS (its graphics build step runs only on Apple hosts). GitHub's full macOS run on this branch, https://github.com/rpmessner/docket/actions/runs/49947670288, executes these tests there; I will not merge until it passes. The two writers are threads in one process, not separate processes.

Nothing to try: tests only.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

🤖 Generated with [Claude Code](https://claude.com/claude-code)
