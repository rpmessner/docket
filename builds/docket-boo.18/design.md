# Home’s Copy number tooltip: two options

**Cause.** Home puts the 144 px Copy number bubble above the copy icon and aligns their left edges. The icon is at the right of the card, so the bubble crosses into the next lane and covers the start of “Finishing up.” The heading is visible above and to the right of the bubble, not through its fill. GPUI already draws this bubble after the regular lane content. Raising its draw priority alone would leave the same overlap.

**A · Above the lane headings.** Keep the left edge aligned with the icon and lift the bubble 40 px. The heading stays readable, but the bubble still crosses the gutter and the next lane’s top border.

**B · Inside the lane.** Keep the original height above the icon, align the bubble’s right edge with the icon, and use a 108 px bubble instead of 144 px. The label remains on one line. Both options leave the wording and trigger alone.

**Pick B.** It keeps the tooltip closest to its button and leaves the next lane untouched. A clears the heading too, but the larger gap to the icon and the overlap across two lane borders make it less clear which card the tooltip belongs to.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-boo.18/wide` · Hover the copy icon on the first Building card beside Finishing up, with Home at full width (1600 × 1000). | [Main](design/before-wide.png) | [Above the headings](design/A-wide.png) | [Inside Building](design/B-wide.png) |
| `docket-boo.18/narrow` · Same card with the Review desk open (1280 × 760, Home at 70%). | [Main](design/before-narrow.png) | [Above the headings](design/A-narrow.png) | [Inside Building](design/B-narrow.png) |

All six pictures are native release builds from upstream main `151a8520`, with the same dark theme and fictional Harbor tickets in private Sway. Herdr and forge reads were stubbed. The picture attached to the ticket is from `69088bbd`.

**Other tooltips.** Home’s ticket-title tooltip uses GPUI’s cursor-positioned `.tooltip(...)`, not this fixed offset. The Review desk toggle has a below-button anchor, and the other number rail already anchors left. None uses the Home copy icon’s right-spilling offset; this is not a reason to change the window’s shared tooltip layer. This is a source check, not a visual audit of the other tooltips.

| Ticket check | What the pictures show and what to check in the build |
| --- | --- |
| Read the whole tooltip and the next heading. | Both options pass in both views. Pixel comparison confirms that main covers heading pixels, A leaves the heading alone, and B leaves the whole checked area of Finishing up unchanged. Repeat at the lane and split breakpoints with occupied neighboring lanes. |
| Keep the words and trigger as they are. | All six hover frames read “Copy number”; all six tooltips disappeared when the pointer left. The prototype only changes the bubble’s anchor and width. In the build, verify keyboard focus, click-to-copy and “Copied” feedback. |
| Keep the tooltip readable while scrolling. | Not exercised here. In the build, try a later card near the top of the visible Home scroll area and check that the tooltip is not clipped. |
