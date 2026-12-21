## Summary

Tickets: docket-5de
Design: docket-5de docket-q-cdfec491d676f653 dd855549557f4c7003cffaf308e0180670ca21ee952e8d0d1ac29f0028a738dc Requests menu
Visual change: docket-5de/request-buttons-1198-dark: the top bar shows one "2 repo requests" button instead of a strip of review buttons (1198 dark).
Visual change: docket-5de/request-buttons-658-light: the same button fits at 658 light, where the old strip clipped its second button.
Visual change: docket-5de/request-menu-open-1198-dark: the menu opens under the button with one row per request (1198 dark).
Visual change: docket-5de/request-menu-open-658-light: the open menu at 658 light.

The top bar no longer clips repo request buttons: one **N repo requests** button opens a menu of the requests.

```text
top bar
  0 requests   -> no button, no divider
  1 request    -> "1 repo request"
  N requests   -> "N repo requests" ▾
    menu under the trigger, scrolls when long
    Enter/Space open, arrows move, Escape closes (focus stays on the trigger)
    row -> the existing review for that repo
```

The open/closed state is a `docket_fsm::machine!`. The ticket's other two items were already handled: chip centring by #407, and the Answered count is gone with #451.

## Try it

From the build worktree `~/dev/utils/docket-5de`, `python3 target/reqmenu-capture/capture.py after target/debug/docket 658 light 570,32 590,106:review` starts and closes an isolated headless window with made-up repos. In `evidence/after-658-light-open.png` the whole count button and both review rows show.

## Evidence

Captured: b6c30477891ab8c4b84c2d69c0cd3ee0dfb21034 6a5454a4484ea0295d9b060f0b67f9011723cb36

Native window captures with made-up projects and requests, before at the integration tip and after at the merged head. The old build has no menu, so its open-state picture shows the review reached from the old inline button.

- **Before:** `repo_request_count_fits_instead_of_clipping_inline_requests` failed at 658 px (no single count trigger), and the native baseline clipped the second review button at both widths.
- **After:** 20 top-bar input tests and the 3 onboarding tests (Add, Decline, stale-request refusal through the menu) pass. On headless Sway: Escape closes, Enter and Space reopen from the same focus, Down+Enter opens lookout, a click opens papertrail, and a 480 px window with 49 requests reaches the last row by keyboard. In the changed area the captures differ from the picked pictures by at most 0.35% at a 6% colour tolerance.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 06503124 on base ebe4d3b2; publish reruns it on the merged head.
- **Not verified:** native macOS and assistive technology.

## Merge Danger

**Door:** two-way

**Blast Radius:** top bar

The wire field `scroll.repos` still exists and now always reports `[0.0, 0.0]`, since the horizontal strip is gone.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
