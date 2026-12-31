---
id: docket-mtc
title: "Allow dismissing bottom-right board error banners"
type: feature
status: open
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-31
closed: null
close_reason: null
---

## For you
The error banners that pop up in the lower-right corner of the board (such as when a card move is refused) have a close button (`×`) and dismiss on click or `Esc`, so they don't sit over the board indefinitely.

## Why now
Owner, 2026-12-31: "we should be able to dismiss the little error flags that pop up in the lower right". Today `board_feedback` (`crates/docket-window/src/home/board/moves.rs:409`) renders an error toast at `.right_2().bottom_2()` with no dismiss control.

## Touches
- `crates/docket-window/src/home/board/moves.rs` (`board_feedback` and its stored feedback state): add a compact dismiss (`×`) button on the banner and clear the banner on click (and on `Esc` when no higher overlay/drawer is open).
- Also check any sibling floating feedback banners (e.g. `home/epics/start.rs` `feedback`) so all lower-right error banners share the same dismissible behavior.
- Input tests in `crates/docket-window/src/input_tests/` verifying the banner appears on a refused move and disappears when dismissed.

## Leaves alone
- The underlying board move validation rules and error messages.
- Modal overlays and drawers.

## How to check
- `scripts/gate.sh` passes.
- Trigger a refused board move (e.g. dragging a `decision` card to Ready), verify the lower-right banner shows a `×` button, and clicking it (or pressing `Esc`) dismisses the banner cleanly.

## Risk or cost
Low; small UI addition in `docket-window`.

## Visual change
Yes
