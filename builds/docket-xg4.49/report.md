# docket-xg4.49 design round (draft, no Image: lines yet)

One option, `stacked`. Throwaway prototype commit on design/docket-xg4.49-withdrawn-narrow.

I reproduced the defect first. I opened Answered at 1198 and moved the divider until the panel row was 291 px. The title column was 42 px wide and wrapped to one or two letters per line (see `before.png`).

## Option `stacked`
When the panel is split and under 500 px wide (the cut the answered rows use for `roomy`), the withdrawn row has two lines:
1. The title (14 px medium), cut with an ellipsis, with the chevron at the right edge.
2. The facts: ticket, Withdrawn pill, "Withdrawn Dec 17".

The row is 60 px tall. The wide layout and the expanded detail are untouched.

## Pictures (one folder per state; each has before.png and stacked.png)
- narrow-long-1198-dark: long title between answered rows
- narrow-short-1198-dark: short title ("Keep the Dec ferry?")
- narrow-long-1198-light: long title, light
- narrow-expanded-1198-dark: expanded detail under the stacked row
- wide-658-light: wide row, unchanged (before and stacked match)

## Findings
- The answered rows beside it in this narrow panel are one line each (date, title, answer, ticket), 36 px tall. The stacked row is 24 px taller. A one-line withdrawn row cannot keep the pill and date readable at 290 px.
- 658 px has no side panel (single pane, full width), so the change only shows at 1198 with a narrowed panel. The 658 light picture confirms the wide row is unchanged.
- Short titles use the same two-line shape, so row height does not jump with title length.
- The narrow check is `decision_width() < 500`.
- Not built for real: no tests, no gate (design round).

## Images
Image: https://github.com/rpmessner/docket/blob/a1bdb03425acb687efd24ace00d1d00001298f51/docket-xg4.49/narrow-long-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a1bdb03425acb687efd24ace00d1d00001298f51/docket-xg4.49/narrow-long-1198-dark/stacked.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a1bdb03425acb687efd24ace00d1d00001298f51/docket-xg4.49/narrow-short-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a1bdb03425acb687efd24ace00d1d00001298f51/docket-xg4.49/narrow-short-1198-dark/stacked.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a1bdb03425acb687efd24ace00d1d00001298f51/docket-xg4.49/narrow-long-1198-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a1bdb03425acb687efd24ace00d1d00001298f51/docket-xg4.49/narrow-long-1198-light/stacked.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a1bdb03425acb687efd24ace00d1d00001298f51/docket-xg4.49/narrow-expanded-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a1bdb03425acb687efd24ace00d1d00001298f51/docket-xg4.49/narrow-expanded-1198-dark/stacked.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a1bdb03425acb687efd24ace00d1d00001298f51/docket-xg4.49/wide-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a1bdb03425acb687efd24ace00d1d00001298f51/docket-xg4.49/wide-658-light/stacked.png?raw=true
