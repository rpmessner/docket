## Summary

`docket stalled --json` now returns the whole board a coordinator needs, in one call. You asked to "critique our integrations with our various python scripts and see if things can be brought inside the app if appropriate and it would make things faster"; `go-state.py` started docket at least seven times per turn and worked these out itself.

```diff
 docket stalled --json
   tickets, skipped                                   (unchanged, same bytes)
+  board: work | empty
+  stale_holds        age and reason
+  finished_epics
+  go_outside_queue   approved work the queue does not list, and why
+  needs_design, needs_attention
+  unreported         builds whose session stopped with a report nobody read;
+                     unknown, never guessed, when Herdr does not answer
```

The rules are docket's own. Two of the script's copies had drifted, in principle: it treated any hold older than an hour as stale, where docket ages only one kind; and it called an epic finished when its direct children were closed, where docket requires no open descendants. On this repository's real tickets the two gave the same answers today, so nothing changes in what stops a coordinator now. The script itself is not changed here; the skills repository switches over separately.

## Try it

After this is installed, from the docket checkout: `docket stalled --json`. The output has the new keys; `docket stalled` in a terminal prints the same text as before.

## Evidence

- **Before:** `go-state.py` median 1.52 s on this repository (three runs).
  **After:** the one docket call, median 0.50 s, about three times faster.
- Existing output is unchanged: the `tickets` and `skipped` values equal the installed build's on the real repository, and the terminal text is identical.
- Thirteen tests through the real binary: direct against descendant completion, stale age, duplicate asks, hidden approvals, design waits, attention and skipped rows, the current round and branch, and Herdr absent.
- Two faults found in review and fixed, each with a test that failed first: an offline board offered claimed tickets the queue did not; and an alert in the script (your hold beside an open pull request with no session) had never fired because of the order it checked in. It now does.
- `scripts/gate.sh` exited 0.

**Not verified:** nothing calls the new keys yet, so turn ends are not faster until the skills side switches. Timings were taken with other builds running.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

New keys on one read-only command; existing keys and text pinned by tests.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
