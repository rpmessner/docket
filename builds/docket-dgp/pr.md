## Summary

Tickets: docket-dgp

Design: None: nothing a user sees changes.

The coordinator that merges a pull request no longer gets the "is merged" line for it. Pull request 258 suppressed the line only while that coordinator still held the ticket on the pull request; closing out releases the hold within seconds, so the line arrived anyway (pull requests 260, 261 and 264 on 2026-12-16).

```diff
 the window reads the open pull requests
+  remembers, per pull request, which session holds its ticket on it
 a pull request is seen merged
   a current hold links to it          → use that holder, as before
+  no current hold links to it         → use the holder remembered from the last read
   holder is the session that would be told → no "is merged" line
   anyone else, or nobody held it      → the line is sent, as before
```

The memory is in the window only: no new file. No change to notice wording.

## Evidence

- A new test failed on the base: after the hold was released and the ticket closed, one "is merged" line was still sent. It passes now, in both orders (merge seen first, release seen first).
- Unchanged and tested: a different holder, an unrelated pull request, no hold, a watched pull request, and one closed without merging.
- `scripts/gate.sh` exited 0: 974 tests passed.

Nothing to try: the change is in what agents are told.

**Not verified:** live delivery through Herdr, and a restart of the window between the hold and the merge (the memory does not survive one, so that merge would notify as before).

## Merge Danger

**Door:** two-way

**Blast Radius:** notices

The holder is a stand-in for "who merged", not proof. If someone else merges a pull request that a coordinator holds, between two reads, that coordinator gets no line; its stop check still sees the hold on a merged pull request. The window now also loads the project's tickets in the background on each read that finds open pull requests, where before it did so only when one had merged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
