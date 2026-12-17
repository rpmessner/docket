## Summary

Tickets: docket-lqi.14

Design: None: nothing a user sees changes.

A third swipe trace for the owner to run on work_mac. The detailed trace could not settle how to turn a two-finger swipe into Back: its Back row replays the same way whether the second leftward run was a second swipe or the coast after the first. The new `pair` mode records one Back and one reversed Back separately, and asks macOS itself whether each finished a page turn.

```text
scripts/mac/run.py pair
  isolated demo window, Swipe between pages on
  prompt 1: one brisk Back over empty space, Return
  prompt 2: start Back, reverse before lifting, Return
  per half: ordered native phases with signed X, momentum marks,
            AppKit tracker start and its final amount (-1/1 page, 0 back to origin)
  RESULT: PASS = both samples complete and usable (not a navigation verdict)
```

The AppKit tracker runs only in `pair` mode; ordinary scrolling and navigation are unchanged. No translation yet: that waits for this trace.

## Try it

Owner only, on work_mac, after the merge; I file it as a step with one command per line.

## Evidence

- The build replayed two different gesture streams through the detail judge and got the exact Back row both times: the reason the old trace cannot decide.
- New Python replay tests cover signed reversal, momentum boundaries, overlapping tracker IDs, missing completion, malformed input and the Return separator; Rust tests cover when tracking starts and physical end versus completion.
- `scripts/gate.sh` exited 0 on Linux (40 platform and 592 window tests).
- Mac build and tests: GitHub's full macOS run on this branch, https://github.com/rpmessner/docket/actions/runs/49957451389. The Mac-only tracker code could not link on Linux; I will not merge until this run passes.

## Merge Danger

**Door:** two-way

**Blast Radius:** Mac trace mode (new dependency `block2`, already in the lock file)

🤖 Generated with [Claude Code](https://claude.com/claude-code)
