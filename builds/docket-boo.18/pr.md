## Summary

Home's Copy number tooltip now stays inside its own lane, so it no longer covers the next lane's heading.

```diff
 copy tooltip (number.rs, via kit.rs)
-  anchor: bubble's left edge = icon's left edge; width 144 px   # runs right, into the next lane
+  anchor: bubble's right edge = icon's right edge; width 108 px # stays inside the card
   height above the icon, words and triggers: unchanged
```

The cause was placement, not drawing order: the tooltip was already drawn on top, but its left anchor and width carried it past the card's right edge. The copy tooltip on the other number rail is unchanged.

Tickets: docket-boo.18
Design: docket-boo.18 docket-q-33c25da1a8d4702c 07a53326fa24c27a728f6063b4845adf62ce69c5cd5a26e83daa7a911a273d01 B: inside the lane
Visual change: docket-boo.18/wide: the Copy number bubble lines up with the icon's right edge and stays inside the Building lane
Visual change: docket-boo.18/narrow: the same with the review desk open

## Try it

On Home, hover the copy icon on the first Building card beside an occupied Finishing up lane. The whole "Copy number" label fits on one line and the Finishing up heading stays clear. Tab to the icon to get the same bubble; Enter or a click copies the number and shows "Copied".

## Evidence

Made-up Harbor data in a private Sway session, release builds on both sides, same theme and Herdr/forge stubs; only the tooltip pixels differ.

Captured: f47bef5c639a68a0f0937db8d33ea4060132748e 98831e947b9a2d7538070435b4b5d76016f2bfa7

| Change | Before | After |
| --- | --- | --- |
| docket-boo.18/wide | ![before](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/wide/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/wide/build-after.png?raw=true) |
| docket-boo.18/narrow | ![before](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/narrow/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/narrow/build-after.png?raw=true) |

Other states, after: both sides of each lane breakpoint ![883 px](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/extras/build-after-lane-883.png?raw=true) ![884 px](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/extras/build-after-lane-884.png?raw=true) ![1333 px](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/extras/build-after-lane-1333.png?raw=true) ![1334 px](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/extras/build-after-lane-1334.png?raw=true) and the split breakpoints ![split 859 px](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/extras/build-after-split-859.png?raw=true) ![split 860 px](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/extras/build-after-split-860.png?raw=true) ![split 1179 px](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/extras/build-after-split-1179.png?raw=true) ![split 1180 px](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/extras/build-after-split-1180.png?raw=true) ![split 1629 px](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/extras/build-after-split-1629.png?raw=true) ![split 1630 px](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/extras/build-after-split-1630.png?raw=true) · keyboard focus ![keyboard](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/extras/build-keyboard.png?raw=true) · Copied ![copied](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/extras/build-copied.png?raw=true) · a scrolled card near the top of Home ![scrolled](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/extras/build-scrolled.png?raw=true) · the existing ⋯ menu beside it ![menu](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.18/extras/build-home-epic-actions.png?raw=true).

- New window test (`input_tests/home.rs`) checks the bubble stays inside its card: the old bubble reached 444.5 px against the card's 342.5 px right edge.
- All 11 focused Home tests pass. `cargo test --workspace --locked --no-fail-fast` at the head: 2,804 passed (1,243 window tests), 7 failed. The seven are `docket-cli` `slots::window` tests that fail the same way on clean main c72a6777, while a real foreman is connected (docket-b0g, being fixed separately).
- `scripts/gate.sh` on Rust 1.101.0 stops at Clippy with the same eight findings as clean main (fixed separately by docket-cc1). No-desktop build, `cargo deny`, lint floor, text guard and script tests passed.

## Merge Danger

**Door:** two-way. Placement and width of one tooltip.

**Blast Radius:** small. Home's Copy number tooltip.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
