## Summary

```text
Board:  card -> its Open build shortcut -> next card   (Shift+Tab reverses)
Graph:  batch preview -> toolbar -> card's shortcut -> next control
Enter on a focused shortcut -> focus the build in Herdr once
Tooltip "Open build in Herdr" -> one line on both panes
```

Tickets: docket-c9s.9
Design: docket-c9s.9 docket-q-e48730cd3606a919 042db27659549863d4266e11fc9188b17eb48212883d4d5c14934d4d6d114b13 Fix tooltip and Graph order
Visual change: docket-c9s.9/board-tab-1198-dark: Tab from a Board card lands on its Open build shortcut with the focus ring and a one-line tooltip.
Visual change: docket-c9s.9/board-tab-658-light: The same Board order and one-line tooltip in the narrow light window.
Visual change: docket-c9s.9/graph-shift-tab-1198-dark: On Graph, Tab leaves the batch preview through the toolbar and reaches the card's shortcut.
Visual change: docket-c9s.9/graph-shift-tab-658-light: The same Graph order in the narrow light window.
Visual change: docket-c9s.9/board-card-1198-dark: The Board card keeps its own focus stop before the shortcut.
Visual change: docket-c9s.9/board-card-658-light: The same card focus in the narrow light window.

Keyboard users can reach a running build's Open build shortcut on the Board and the Graph. Pointer behaviour, hover tooltips and Work approvals are unchanged.

## Try it

With a build running on this machine, open Tickets → Board and press Tab until a card with a build is focused, then Tab once more: the shortcut gets the focus ring and the tooltip "Open build in Herdr" on one line. Press Enter: Herdr focuses the build once, and the card does not open. On Graph, Tab from the batch preview goes through the toolbar to the same shortcut.

## Evidence

Captured: d1d3a1c422bf105c9dd77117cd6b3c0012752c4c 72538a3880ea7b21ce6d4fe1447c46f014a7fa0d

- Red, then green: `graph_tabs_through_the_toolbar_after_dismissing_batch_preview` failed because focus skipped the toolbar; `build_shortcut_focus_tooltip_is_one_line` failed with a 286 px tall tooltip; `build_shortcut_enter_focuses_herdr_once` recorded two focus calls for one Enter. All pass now at both widths. `board_tabs_between_cards_via_the_local_build_shortcut` passed before and after, forward and reverse.
- `cargo test -p docket-window --locked input_tests::open_build` passed 6/6, including the pointer, stale shortcut and remote card tests.
- The retaken pictures differ from the accepted ones only in frames of existing animations (Building glyphs, pulsing marks, the moving dependency dot).
- Pictures use made-up data in a private headless Sway, with a recording Herdr stub.

## Merge Danger

**Door:** two-way

Focus order and activation only; activation still runs through the existing Open build state machine and rechecks the terminal first.

**Blast Radius:** keyboard

Tab order on the Board and the Graph changes for every keyboard user.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
