# docket-t9p report (design round, DRAFT: no Image: lines yet)

Mockups only. Captures are the real window (`docket ui shot`) in a private headless Sway on a scratch copy of the tickets, docket-n0r graph, three binaries (today, A, B) built from the prototype on `design/docket-t9p-blocks-label`. Pictures: `~/dev/utils/docket-worktrees/docket-t9p-blocks-label/.pi/design/docket-t9p/`.

## Finding
- The label in code is **"unblocks N"**, not "blocks N". It is cut to "blocks N" / "locks N" because the secondary box is `flex_1 min_w_0 overflow_hidden justify_end`: when ID + label + status word (194 px inner width) don't fit, the start of the label is clipped behind the ID. On docket-n0r.3 and .5 it overflows; .4 (shorter ID) happens to fit.
- At 800 wide (65% zoom) cards are under 155 px, so the label and status word drop out entirely today. That is unchanged by both options, so the narrow pictures show no label in any state.

## Options
- **before**: today. `before-card-wide`, `before-card-narrow`, `before-header-closeup`.
- **A: label stays on the ID line, never clipped; the ID shortens.** Label box becomes `flex_none`, the ID truncates with an ellipsis. Label is whole, but the IDs read "docket-n…" / "docket-n0…" and lose the part that tells tickets apart (".3", ".5"). Pictures: `a-card-wide`, `a-card-narrow`, `a-header-closeup`.
- **B (recommended): label moves to the right end of the title line.** The header is only ID + status word; "unblocks N" sits muted on the title line, right-aligned; the title shortens ("Merges follow the pro…"). IDs are always whole, the label is whole, nothing overlaps. Card size and positions unchanged. Pictures: `b-card-wide`, `b-card-narrow`, `b-header-closeup`.

## Notes for B
- Compact cards (height < 27 px, no title row) would lose the label; today they show it in the header. Real build needs a rule for that (keep it in the header there).
- The label rule keeps today's conditions (hidden in review, Closed, Building, and under 155 px width).
- Prototype only; not published. Prototype code is a throwaway.

## Changes pictured
Two changes, each shown before, A, B in that order. The narrow (800 dark) pictures are left out: the label is hidden at 800 in every state.
- `docket-t9p/card-wide`: whole docket-n0r graph cards, 1600 light.
- `docket-t9p/header-closeup`: header of docket-n0r.3/.4/.5/.9 at 2x.

Image: https://github.com/rpmessner/docket/blob/f175c826f97cd412fadbeeb7ec5f6bbead659479/docket-t9p/card-wide/before-card-wide.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f175c826f97cd412fadbeeb7ec5f6bbead659479/docket-t9p/card-wide/a-card-wide.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f175c826f97cd412fadbeeb7ec5f6bbead659479/docket-t9p/card-wide/b-card-wide.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f175c826f97cd412fadbeeb7ec5f6bbead659479/docket-t9p/header-closeup/before-header-closeup.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f175c826f97cd412fadbeeb7ec5f6bbead659479/docket-t9p/header-closeup/a-header-closeup.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f175c826f97cd412fadbeeb7ec5f6bbead659479/docket-t9p/header-closeup/b-header-closeup.png?raw=true

## Unverified
- Not checked: dark at 1600, light at 800, other epics, compact zoom levels.
