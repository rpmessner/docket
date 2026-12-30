## Summary

Do first, your pick B: an approved ticket gets **Do first**. Once added, a **First: 2 of 3** control opens a preview of its neighbours across projects, where you move or remove it, with Undo. Approval stays a separate decision.

```text
next free build slot goes to
  1. builds already begun
  2. your First list, in order, plus whatever blocks each one (in any project)
  3. P0, then the existing tiers
  each project keeps its guaranteed slot and limits
```

- Adding a directly paused ticket to First resumes it. New paused work can't start.
- Owner command line: `docket first <id> (add|earlier|later|remove) --owner`.
- On an undecided ticket, Approval → Do first adds it and leaves it undecided.

Tickets: docket-8xg.2
Design: docket-8xg.2 docket-q-c2b5dea3adb9ab49 7f367fdf518d6b9f6ce62030335bee7e0ffee47991de4b54aabf2e59bbd9cce2 B: a 'First: 2 of 3' control that opens a preview
Visual change: docket-8xg.2/do-first: Do first on an approved ticket, which can still be blocked
Visual change: docket-8xg.2/lane-order: the ticket's cross-project position and how to move it
Visual change: docket-8xg.2/reorder-feedback: the changed position, with Undo
Visual change: docket-8xg.2/not-first: removing the ticket from First brings back Do first, with Undo; approval stays
Visual change: docket-8xg.2/approval: Do first in the menu before approval; adding it leaves approval undecided
Visual change: docket-8xg.2/pause: Do first also resumes a directly paused ticket, then shows its new place, with Undo

## Try it

Rebuild and relaunch the window. On an approved, blocked ticket, choose **Do first**, open **First: 1 of N**, move it and choose **Undo**. On an undecided ticket, choose **Approval → Do first**: it joins First and stays undecided.

## Evidence

Captured: 22a8f94699955e7e2b6e656d145fe9932444d2e9 480538ffe946e3da8e55cbed1ee8d6c3e3a2cecb

Both sides come from regular builds in a private Sway session at 1600 × 900, with made-up projects and the same isolated endpoints.

| Change | Before | After |
| --- | --- | --- |
| docket-8xg.2/do-first | ![before](https://github.com/rpmessner/docket/blob/4558a37bce7b6d0312b1d61df7d74036b7306da4/docket-8xg.2/do-first/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4558a37bce7b6d0312b1d61df7d74036b7306da4/docket-8xg.2/do-first/build-after.png?raw=true) |
| docket-8xg.2/lane-order | ![before](https://github.com/rpmessner/docket/blob/4558a37bce7b6d0312b1d61df7d74036b7306da4/docket-8xg.2/lane-order/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4558a37bce7b6d0312b1d61df7d74036b7306da4/docket-8xg.2/lane-order/build-after.png?raw=true) |
| docket-8xg.2/reorder-feedback | ![before](https://github.com/rpmessner/docket/blob/4558a37bce7b6d0312b1d61df7d74036b7306da4/docket-8xg.2/reorder-feedback/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4558a37bce7b6d0312b1d61df7d74036b7306da4/docket-8xg.2/reorder-feedback/build-after.png?raw=true) |
| docket-8xg.2/not-first | ![before](https://github.com/rpmessner/docket/blob/4558a37bce7b6d0312b1d61df7d74036b7306da4/docket-8xg.2/not-first/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4558a37bce7b6d0312b1d61df7d74036b7306da4/docket-8xg.2/not-first/build-after.png?raw=true) |
| docket-8xg.2/approval | ![before](https://github.com/rpmessner/docket/blob/4558a37bce7b6d0312b1d61df7d74036b7306da4/docket-8xg.2/approval/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4558a37bce7b6d0312b1d61df7d74036b7306da4/docket-8xg.2/approval/build-after.png?raw=true) |
| docket-8xg.2/pause | ![before](https://github.com/rpmessner/docket/blob/4558a37bce7b6d0312b1d61df7d74036b7306da4/docket-8xg.2/pause/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4558a37bce7b6d0312b1d61df7d74036b7306da4/docket-8xg.2/pause/build-after.png?raw=true) |

- A command-line test gives the next shared slot to a blocker of a blocker in another project, ahead of unrelated P0 work, while a third project keeps its guaranteed slot. The empty-list replay still matches its pinned results.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the merged commit, with `DOCKET_CAPACITY_EXHAUSTIVE=1`.
- `.agents/skills/verify-slots/verify-slots.sh` exited 0 with 6 capacity-model tests and 4 binary lock tests. `.agents/skills/verify-collisions/verify-collisions.sh` exited 0 with 15 tests; the largest search covered 410,204 states. Both ran on 89988088, before the merges, which didn't touch the ranker or models.
- After the merge, the approval feedback link and the Do first menu item moved onto the shared control kit that #661 requires, with no layout change.
- Not tested: losing the process between the First write and the Pause write. An ordinary write failure rolls both back.

## Merge Danger

**Door:** two-way

**Blast Radius:** slots

This changes the order in which every project's builds get slots. An empty First list keeps today's order, which the replay test pins. Removing the feature leaves an unused First list on disk.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
