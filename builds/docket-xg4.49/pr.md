## Summary

In a narrow Answered side panel, a withdrawn question reads like the answered rows beside it instead of wrapping its title one letter per line.

```diff
 split Answered panel, under 500 px
-  W   ferry-3  [Withdrawn]  Withdrawn Dec 23  >
-  h
-  e ...
+  When should off-season departur…                 >
+  ferry-3  [Withdrawn]  Withdrawn Dec 23
```

Tickets: docket-xg4.49
Design: docket-xg4.49 docket-q-0c36e184dfa1beb4 933fbdc5348d8aad48132c1f732ecb6b9dca68a94c647de53a080e94681051d7 Two-line row (mockup)
Visual change: docket-xg4.49/narrow-long-1198-dark: A long withdrawn title is one line cut with an ellipsis, with ticket, pill and date below.
Visual change: docket-xg4.49/narrow-short-1198-dark: A short title uses the same two-line shape.
Visual change: docket-xg4.49/narrow-long-1198-light: The long title in the light theme.
Visual change: docket-xg4.49/narrow-expanded-1198-dark: The expanded detail opens under the two-line row.
Visual change: docket-xg4.49/wide-658-light: The wide row is unchanged.

The narrow check is `decision_width() < 500`, the same cut the answered rows use. The row is 60 px; the wide layout approved in docket-xg4.27 and the expanded detail are untouched. Code: `crates/docket-window/src/answered/withdrawn.rs`.

## Try it

Open Review desk → History → Answered questions, split the window so the side panel is about 290 px wide, and look at a withdrawn question: its title sits on one line with an ellipsis, and the ticket, Withdrawn pill and date sit below it.

## Evidence

`input_tests::answered::narrow_withdrawn_row_stacks_title_over_facts`, red before the change ("the title gets the row width, not 7px"), green after. The existing wide-layout withdrawn tests still pass.

Pictures are from the real build in a private headless Sway with made-up data.

Captured: f0b9d14a47ba9e59f39e7d67f58d98aa525ff9bc ee317ee4ade48f2f4a72a425b1405de0d143a844

Final gate: `scripts/gate.sh` through `closeout.py gate`, passing at ee317ee4.

## Merge Danger

**Door:** two-way

**Blast Radius:** layout

One row layout in a narrow panel.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
