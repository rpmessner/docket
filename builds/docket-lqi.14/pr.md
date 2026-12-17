## Summary

Tickets: docket-lqi.14

Design: None: nothing a user sees changes.

Two-finger swipes on a Mac trackpad now go Back and Forward in the docket window. macOS decides, not us: on an eligible horizontal scroll start, the window asks AppKit to track the swipe (`trackSwipeEvent`, the mechanism browsers use for page navigation), and acts once on its verdict.

```text
eligible scroll start  (precise, direct, horizontal, Began, Swipe between pages on, not momentum)
  and no view claimed it (Graph and the tab strip pan instead)
    -> AppKit tracks the swipe
         completed -1  -> Back once
         completed +1  -> Forward once
         returned to 0, cancelled, never started -> nothing
```

No navigation from distance or momentum. Remote tabs travel their own history. The `pair` and `detail` trace modes are unchanged.

## Try it

In Docket on the Mac, open a ticket. Swipe right with two fingers: it goes back. Swipe left: it goes forward. Start a swipe and reverse it: it stays put.

## Evidence

- Tests written failing first: one Back at -1, one Forward at +1, no repeats, nothing on reversal, cancellation, or with no start; eligibility rejects disabled, imprecise, momentum, non-Began and vertical input.
- Headless window: the same page-sized stroke pans the Graph without travelling, then travels from the Timeline; remote Back and Forward stay on the selected machine.
- `scripts/gate.sh` exited 0 on Linux (43 platform, 593 window tests).
- Mac build and tests: GitHub's full macOS run on this branch, https://github.com/rpmessner/docket/actions/runs/49967453680. I will not merge until it passes.

## Merge Danger

**Door:** two-way

**Blast Radius:** Mac trackpad input

🤖 Generated with [Claude Code](https://claude.com/claude-code)
